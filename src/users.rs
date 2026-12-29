//! 사용자 프로필 캐시, 국가 판별, 커밋 이메일의 GitHub 연동 확인.

use crate::github::Gh;
use anyhow::Result;
use chrono::{Duration, Utc};
use regex::Regex;
use rusqlite::{Connection, params};
use std::sync::LazyLock;

const BATCH: usize = 50;
/// 프로필과 이메일 연동은 이 주기로 다시 확인한다.
const REFRESH_DAYS: i64 = 7;

static LOGIN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z0-9-]{1,39}$").unwrap());

/// 기여 기록에 나온 GitHub 계정의 프로필(이름, location, 아바타)을 캐시한다.
pub fn refresh_profiles(gh: &Gh, conn: &Connection) -> Result<()> {
    let stale = (Utc::now() - Duration::days(REFRESH_DAYS)).to_rfc3339();
    let logins: Vec<String> = conn
        .prepare(
            "SELECT DISTINCT c.author_login FROM contributions c
             LEFT JOIN users u ON u.login = c.author_login
             WHERE c.author_login IS NOT NULL AND (u.login IS NULL OR u.fetched_at < ?1)",
        )?
        .query_map([&stale], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;

    let logins: Vec<String> = logins.into_iter().filter(|l| LOGIN_RE.is_match(l)).collect();
    eprintln!("프로필 갱신 대상 {}명", logins.len());

    for (i, chunk) in logins.chunks(BATCH).enumerate() {
        let fields: String = chunk
            .iter()
            .enumerate()
            .map(|(j, login)| format!("u{j}: user(login: \"{login}\") {{ login name location avatarUrl(size: 80) }}\n"))
            .collect();
        let data = gh.query(&format!("query {{ rateLimit {{ remaining resetAt }}\n{fields} }}"), serde_json::json!({}))?;
        let now = Utc::now().to_rfc3339();
        for (j, login) in chunk.iter().enumerate() {
            let u = &data[format!("u{j}")];
            // 조직 계정이나 사라진 계정은 null이다. 빈 행을 남겨 매번 다시 조회하지 않게 한다.
            conn.execute(
                "INSERT OR REPLACE INTO users (login, name, location, avatar_url, fetched_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![login, u["name"].as_str(), u["location"].as_str(), u["avatarUrl"].as_str(), now],
            )?;
        }
        if (i + 1) % 20 == 0 {
            eprintln!("  프로필 {}명 완료", (i + 1) * BATCH);
        }
    }
    Ok(())
}

/// login이 없는 커밋 이메일이 그 사이 GitHub 계정에 연동됐는지 확인한다.
/// 연동됐으면 그 이메일의 모든 기여를 해당 계정으로 옮긴다.
pub fn relink_emails(gh: &Gh, conn: &Connection) -> Result<()> {
    let stale = (Utc::now() - Duration::days(REFRESH_DAYS)).to_rfc3339();
    // 이메일마다 가장 최근 커밋 하나를 고른다. 이메일별 최신 시각을 한 번에 구한 뒤 붙인다
    // (행마다 하위 쿼리를 돌리던 예전 방식은 Chromium을 넣자 82분이 걸렸다). 봇 서비스 계정은 확인하지 않는다.
    let rows: Vec<(String, String, String)> = conn
        .prepare(
            "SELECT c.author_email, c.repo, c.ext_id FROM contributions c
             JOIN (SELECT author_email, MAX(merged_at) AS m FROM contributions
                   WHERE kind = 'commit' AND author_login IS NULL AND author_email IS NOT NULL
                     AND author_email NOT LIKE '%gserviceaccount.com'
                   GROUP BY author_email) x ON x.author_email = c.author_email AND x.m = c.merged_at
             LEFT JOIN email_checks e ON e.email = c.author_email
             WHERE c.author_login IS NULL AND (e.email IS NULL OR e.checked_at < ?1)
             GROUP BY c.author_email",
        )?
        .query_map([&stale], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    eprintln!("이메일 연동 확인 대상 {}개", rows.len());

    let mut linked = 0;
    for chunk in rows.chunks(BATCH) {
        let fields: String = chunk
            .iter()
            .enumerate()
            .map(|(j, (_, repo, sha))| {
                let (owner, name) = repo.split_once('/').unwrap_or((repo, repo));
                format!(
                    "c{j}: repository(owner: \"{owner}\", name: \"{name}\") {{ object(oid: \"{sha}\") {{ ... on Commit {{ author {{ user {{ login }} }} }} }} }}\n"
                )
            })
            .collect();
        let data = gh.query(&format!("query {{ rateLimit {{ remaining resetAt }}\n{fields} }}"), serde_json::json!({}))?;
        let now = Utc::now().to_rfc3339();
        for (j, (email, _, _)) in chunk.iter().enumerate() {
            if let Some(login) = data[format!("c{j}")]["object"]["author"]["user"]["login"].as_str() {
                conn.execute(
                    "UPDATE contributions SET author_login = ?1 WHERE author_email = ?2 AND author_login IS NULL",
                    params![login, email],
                )?;
                linked += 1;
            }
            conn.execute(
                "INSERT OR REPLACE INTO email_checks (email, checked_at) VALUES (?1, ?2)",
                params![email, now],
            )?;
        }
    }
    eprintln!("새로 연동된 이메일 {linked}개");
    Ok(())
}
