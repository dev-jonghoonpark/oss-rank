//! 집계 후 정적 사이트(HTML + JSON)를 만든다.

use crate::config::{FieldsFile, UsersFile};
use crate::country;
use anyhow::Result;
use chrono::{DateTime, Duration, Utc};
use rusqlite::Connection;
use serde::Serialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

const INDEX_HTML: &str = include_str!("../web/index.html");
const DEFAULT_SOURCE_REPO: &str = "dev-jonghoonpark/oss-rank";
/// 프로필 페이지에 보여줄 최근 기여 수.
const PROFILE_ITEMS: usize = 500;

const BOT_LOGINS: &[&str] = &[
    "dependabot",
    "dependabot-preview",
    "renovate",
    "renovate-bot",
    "github-actions",
    "greenkeeper",
    "snyk-bot",
    "pre-commit-ci",
    "k8s-ci-robot",
    "k8s-infra-ci-robot",
    "spring-builds",
    "spring-operator",
    "openjdk-bot",
    "copilot",
    // 일반 계정으로 만든 자동화 계정(machine user). 2026-12-20 수집 데이터에서 확인.
    "robobun",
    "istio-testing",
    "divybot",
    "nathanwhitbot",
    "pytorchupdatebot",
];

fn is_bot(login: Option<&str>, author_type: Option<&str>, name: Option<&str>, email: Option<&str>) -> bool {
    if author_type == Some("Bot") {
        return true;
    }
    if let Some(l) = login.map(str::to_lowercase) {
        if l.ends_with("[bot]")
            || l.ends_with("-bot")
            || l.ends_with("-robot")
            || l.starts_with("bot-")
            || BOT_LOGINS.contains(&l.as_str())
        {
            return true;
        }
    }
    name.is_some_and(|n| n.ends_with("[bot]")) || email.is_some_and(|e| e.contains("[bot]"))
}

/// 이메일 기여자의 공개 키. 이메일 자체는 내보내지 않는다.
/// GitHub login에는 `_`가 들어갈 수 없으므로 접두사로 구분된다.
fn email_key(email: &str) -> String {
    let digest = Sha256::digest(email.as_bytes());
    let hex: String = digest.iter().take(6).map(|b| format!("{b:02x}")).collect();
    format!("_{hex}")
}

#[derive(Default)]
struct Agg {
    login: Option<String>,
    /// 이메일 기여자는 가장 최근 커밋의 작성자 이름.
    commit_name: Option<String>,
    /// repo index -> (최근 12개월, 전체)
    counts: BTreeMap<usize, (u32, u32)>,
    maintainer: BTreeSet<usize>,
    items: Vec<(String, usize, String, String)>,
}

#[derive(Serialize)]
struct RepoOut {
    name: String,
    mode: String,
    fields: Vec<String>,
    eco: String,
    lang: Option<String>,
    desc: Option<String>,
}

pub fn build(
    conn: &Connection,
    users_cfg: &UsersFile,
    fields_cfg: &FieldsFile,
    backfill_since: chrono::NaiveDate,
    out: &Path,
) -> Result<()> {
    let now = Utc::now();
    let window_start = now - Duration::days(365);

    let excluded: HashSet<String> = users_cfg.exclude.iter().map(|l| l.to_lowercase()).collect();
    let overrides: HashMap<String, String> = users_cfg
        .countries
        .iter()
        .map(|c| (c.login.to_lowercase(), c.country.to_uppercase()))
        .collect();

    // 레포 목록
    let mut repos: Vec<RepoOut> = Vec::new();
    let mut repo_idx: HashMap<String, usize> = HashMap::new();
    let mut repo_owner: Vec<(String, Option<String>)> = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT r.name, r.mode, r.owner_type, m.description, m.language, m.topics
             FROM repos r LEFT JOIN repo_meta m ON m.name = r.name WHERE r.active = 1 ORDER BY r.name",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, Option<String>>(5)?,
            ))
        })?;
        for row in rows {
            let (name, mode, owner_type, desc, lang, topics) = row?;
            let topics: Vec<String> = topics.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
            repo_idx.insert(name.clone(), repos.len());
            let owner = name.split('/').next().unwrap_or_default().to_lowercase();
            repo_owner.push((owner, owner_type));
            repos.push(RepoOut {
                fields: fields_cfg.fields_of(&name, &topics),
                eco: fields_cfg.ecosystem_of(&name).to_string(),
                name,
                mode,
                lang,
                desc,
            });
        }
    }

    // 사용자 캐시
    let mut profiles: HashMap<String, (Option<String>, Option<String>, Option<String>)> = HashMap::new();
    {
        let mut stmt = conn.prepare("SELECT login, name, location, avatar_url FROM users")?;
        let rows = stmt.query_map([], |r| {
            Ok((r.get::<_, String>(0)?, (r.get(1)?, r.get(2)?, r.get(3)?)))
        })?;
        for row in rows {
            let (login, p) = row?;
            profiles.insert(login.to_lowercase(), p);
        }
    }

    // 기여 집계. 최신순으로 읽어서 첫 행이 가장 최근 기여가 되게 한다.
    let mut aggs: HashMap<String, Agg> = HashMap::new();
    let mut skipped = (0u32, 0u32); // 봇, 소유자 본인
    {
        let mut stmt = conn.prepare(
            "SELECT repo, kind, url, title, author_login, author_name, author_email,
                    author_type, association, merged_by, merged_at
             FROM contributions ORDER BY merged_at DESC",
        )?;
        let mut rows = stmt.query([])?;
        while let Some(r) = rows.next()? {
            let repo: String = r.get(0)?;
            let Some(&ri) = repo_idx.get(&repo) else { continue };
            let kind: String = r.get(1)?;
            let url: String = r.get(2)?;
            let title: String = r.get(3)?;
            let login: Option<String> = r.get(4)?;
            let name: Option<String> = r.get(5)?;
            let email: Option<String> = r.get(6)?;
            let author_type: Option<String> = r.get(7)?;
            let association: Option<String> = r.get(8)?;
            let merged_by: Option<String> = r.get(9)?;
            let merged_at: String = r.get(10)?;

            if is_bot(login.as_deref(), author_type.as_deref(), name.as_deref(), email.as_deref()) {
                skipped.0 += 1;
                continue;
            }
            // 셀프 머지(작성자 = 머지한 사람)도 센다. GitHub에서는 쓰기 권한이 있어야 머지할 수 있으므로
            // 셀프 머지는 곧 머지 권한자, 즉 메인테이너가 반영한 기여다. 커밋 방식 레포에서 메인테이너가
            // 직접 push한 커밋을 세는 것과도 기준이 같다.
            // (authorAssociation은 조직 멤버십을 비공개로 둔 메인테이너를 CONTRIBUTOR로 보여 주므로 권한 판단에 쓰지 않는다)
            let self_merged = kind == "pr"
                && login.is_some()
                && merged_by.as_deref().map(str::to_lowercase) == login.as_deref().map(str::to_lowercase);
            let (owner, owner_type) = &repo_owner[ri];
            if owner_type.as_deref() == Some("User") && login.as_deref().map(str::to_lowercase).as_deref() == Some(owner.as_str()) {
                skipped.1 += 1;
                continue;
            }

            let key = match (&login, &email) {
                (Some(l), _) => {
                    if excluded.contains(&l.to_lowercase()) {
                        continue;
                    }
                    l.clone()
                }
                (None, Some(e)) => email_key(e),
                (None, None) => continue,
            };

            let agg = aggs.entry(key).or_default();
            if agg.login.is_none() && login.is_some() {
                agg.login = login.clone();
            }
            if agg.commit_name.is_none() {
                agg.commit_name = name.clone();
            }
            let recent = merged_at.parse::<DateTime<Utc>>().map(|t| t >= window_start).unwrap_or(false);
            let entry = agg.counts.entry(ri).or_default();
            entry.1 += 1;
            if recent {
                entry.0 += 1;
            }
            if self_merged || matches!(association.as_deref(), Some("OWNER" | "MEMBER" | "COLLABORATOR")) {
                agg.maintainer.insert(ri);
            }
            if agg.items.len() < PROFILE_ITEMS {
                agg.items.push((merged_at[..10].to_string(), ri, title, url));
            }
        }
    }
    eprintln!(
        "제외: 봇 {}건, 레포 소유자 본인 {}건",
        skipped.0, skipped.1
    );

    // 출력
    let data_dir = out.join("data");
    let profile_dir = data_dir.join("u");
    if profile_dir.exists() {
        std::fs::remove_dir_all(&profile_dir)?;
    }
    std::fs::create_dir_all(&profile_dir)?;

    let mut entries: Vec<(String, Agg)> = aggs.into_iter().collect();
    entries.sort_by_key(|(_, a)| std::cmp::Reverse(a.counts.values().map(|c| c.1).sum::<u32>()));

    let mut contributors = Vec::with_capacity(entries.len());
    let mut kr = 0;
    for (key, agg) in &entries {
        let profile = agg.login.as_ref().and_then(|l| profiles.get(&l.to_lowercase()));
        let country = match &agg.login {
            Some(l) => overrides
                .get(&l.to_lowercase())
                .map(String::as_str)
                .unwrap_or_else(|| country::detect(profile.and_then(|p| p.1.as_deref()))),
            None => country::UNKNOWN,
        };
        if country == "KR" {
            kr += 1;
        }
        let display = match &agg.login {
            Some(l) => profile.and_then(|p| p.0.clone()).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| l.clone()),
            None => agg.commit_name.clone().unwrap_or_else(|| "(이름 없음)".into()),
        };
        let avatar = profile.and_then(|p| p.2.clone());
        let r: Vec<[u32; 3]> = agg.counts.iter().map(|(&ri, &(c12, call))| [ri as u32, c12, call]).collect();
        let m: Vec<usize> = agg.maintainer.iter().copied().collect();

        // 이메일 기여자는 본인 확인용으로 최신 커밋 링크를 단다.
        let latest = if agg.login.is_none() { agg.items.first().map(|i| i.3.clone()) } else { None };
        contributors.push(json!({ "k": key, "l": agg.login, "n": display, "a": avatar, "c": country, "r": r, "m": m, "u": latest }));

        let items: Vec<serde_json::Value> =
            agg.items.iter().map(|(d, ri, t, u)| json!([d, ri, t, u])).collect();
        let profile_json = json!({ "k": key, "l": agg.login, "n": display, "a": avatar, "c": country, "items": items });
        std::fs::write(profile_dir.join(format!("{key}.json")), serde_json::to_vec(&profile_json)?)?;
    }

    let fields: Vec<serde_json::Value> =
        fields_cfg
        .fields
        .iter()
        .map(|f| {
            let subs: Vec<serde_json::Value> = f
                .subs
                .iter()
                .map(|sf| json!({ "key": format!("{}/{}", f.key, sf.key), "name": sf.name, "desc": sf.desc, "kw": sf.keywords }))
                .collect();
            json!({ "key": f.key, "name": f.name, "desc": f.desc, "kw": f.keywords, "subs": subs })
        })
        .collect();
    let ecosystems: Vec<serde_json::Value> =
        fields_cfg.ecosystems.iter().map(|e| json!({ "key": e.key, "name": e.name })).collect();

    let ranking = json!({
        "generated_at": now.to_rfc3339(),
        "window_start": window_start.format("%Y-%m-%d").to_string(),
        "backfill_since": backfill_since.to_string(),
        // 등록 안내 페이지의 이슈 링크에 쓴다. Actions에서는 GITHUB_REPOSITORY가 자동으로 들어온다.
        "source_repo": std::env::var("GITHUB_REPOSITORY").unwrap_or_else(|_| DEFAULT_SOURCE_REPO.to_string()),
        "fields": fields,
        "ecosystems": ecosystems,
        "repos": repos,
        "contributors": contributors,
    });
    std::fs::write(data_dir.join("ranking.json"), serde_json::to_vec(&ranking)?)?;
    std::fs::write(out.join("index.html"), INDEX_HTML)?;
    // GitHub Pages가 `_`로 시작하는 파일을 무시하지 않게 한다.
    std::fs::write(out.join(".nojekyll"), "")?;

    eprintln!(
        "사이트 생성: 기여자 {}명 (한국 {kr}명), 레포 {}개 → {}",
        entries.len(),
        repos.len(),
        out.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bots() {
        assert!(is_bot(Some("dependabot[bot]"), Some("Bot"), None, None));
        assert!(is_bot(Some("k8s-ci-robot"), Some("User"), None, None));
        assert!(is_bot(None, None, Some("renovate[bot]"), Some("29139614+renovate[bot]@users.noreply.github.com")));
        assert!(!is_bot(Some("abbot"), Some("User"), None, None));
        assert!(is_bot(Some("robobun"), None, Some("robobun"), None));
        assert!(is_bot(Some("bot-gradle"), Some("User"), None, None));
        assert!(!is_bot(Some("codeboten"), Some("User"), None, None)); // 사람이다
        assert!(!is_bot(Some("botengyao"), Some("User"), None, None)); // 사람이다
    }

    #[test]
    fn email_key_is_not_a_login() {
        let k = email_key("someone@openjdk.org");
        assert!(k.starts_with('_'));
        assert_eq!(k.len(), 13);
        assert!(!k.contains('@'));
    }
}
