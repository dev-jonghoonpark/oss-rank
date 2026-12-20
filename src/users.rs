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

static KOREA_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(korea|대한민국|한국|🇰🇷|seoul|서울|busan|pusan|부산|incheon|인천|daegu|대구|daejeon|대전|gwangju|광주|ulsan|울산|suwon|수원|seongnam|성남|pangyo|판교|bundang|분당|yongin|용인|gyeonggi|경기|goyang|고양|ilsan|일산|anyang|안양|hwaseong|화성|jeju|제주|sejong|세종|gangnam|강남|cheongju|청주|jeonju|전주|changwon|창원|pohang|포항)",
    )
    .unwrap()
});

/// location 문자열로 국가를 판별한다. KR | OTHER | UNKNOWN
pub fn detect_country(location: Option<&str>) -> &'static str {
    match location.map(str::trim) {
        None | Some("") => "UNKNOWN",
        Some(loc) if loc.to_lowercase().contains("north korea") => "OTHER",
        Some(loc) if KOREA_RE.is_match(loc) => "KR",
        Some(_) => "OTHER",
    }
}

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
    // 이메일마다 가장 최근 커밋 하나를 고른다.
    let rows: Vec<(String, String, String)> = conn
        .prepare(
            "SELECT c.author_email, c.repo, c.ext_id FROM contributions c
             LEFT JOIN email_checks e ON e.email = c.author_email
             WHERE c.kind = 'commit' AND c.author_login IS NULL AND c.author_email IS NOT NULL
               AND (e.email IS NULL OR e.checked_at < ?1)
               AND c.merged_at = (SELECT MAX(c2.merged_at) FROM contributions c2
                                  WHERE c2.author_email = c.author_email AND c2.author_login IS NULL)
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

#[cfg(test)]
mod tests {
    use super::detect_country;

    #[test]
    fn korea_locations() {
        for loc in ["Seoul, Korea", "서울", "Republic of Korea", "Pangyo", "Busan, South Korea", "🇰🇷"] {
            assert_eq!(detect_country(Some(loc)), "KR", "{loc}");
        }
    }

    #[test]
    fn other_and_unknown() {
        assert_eq!(detect_country(Some("Berlin, Germany")), "OTHER");
        assert_eq!(detect_country(Some("North Korea")), "OTHER");
        assert_eq!(detect_country(Some("  ")), "UNKNOWN");
        assert_eq!(detect_country(None), "UNKNOWN");
    }
}
