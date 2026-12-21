//! 레포 메타데이터(설명, 주 언어, 토픽, 스타 수) 수집.

use crate::github::Gh;
use anyhow::Result;
use chrono::{Duration, Utc};
use rusqlite::{Connection, OptionalExtension, params};

const BATCH: usize = 25;
const REFRESH_DAYS: i64 = 7;

/// 메타데이터가 없거나 오래된 레포만 다시 받는다.
pub fn refresh(gh: &Gh, conn: &Connection, repos: &[String]) -> Result<()> {
    let stale = (Utc::now() - Duration::days(REFRESH_DAYS)).to_rfc3339();
    let mut todo = Vec::new();
    for r in repos {
        let fetched: Option<String> =
            conn.query_row("SELECT fetched_at FROM repo_meta WHERE name = ?1", [r], |row| row.get(0)).optional()?;
        if fetched.is_none_or(|f| f < stale) {
            todo.push(r.clone());
        }
    }
    eprintln!("레포 메타데이터 갱신 대상 {}개", todo.len());

    for chunk in todo.chunks(BATCH) {
        let fields: String = chunk
            .iter()
            .enumerate()
            .filter_map(|(j, r)| {
                let (owner, name) = r.split_once('/')?;
                Some(format!(
                    "r{j}: repository(owner: \"{owner}\", name: \"{name}\") {{ description stargazerCount primaryLanguage {{ name }} repositoryTopics(first: 20) {{ nodes {{ topic {{ name }} }} }} }}\n"
                ))
            })
            .collect();
        let data = gh.query(&format!("query {{ rateLimit {{ remaining resetAt }}\n{fields} }}"), serde_json::json!({}))?;
        let now = Utc::now().to_rfc3339();
        for (j, r) in chunk.iter().enumerate() {
            let d = &data[format!("r{j}")];
            if d.is_null() {
                continue;
            }
            let topics: Vec<&str> = d["repositoryTopics"]["nodes"]
                .as_array()
                .map(|ns| ns.iter().filter_map(|n| n["topic"]["name"].as_str()).collect())
                .unwrap_or_default();
            conn.execute(
                "INSERT OR REPLACE INTO repo_meta (name, description, language, topics, stars, fetched_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    r,
                    d["description"].as_str(),
                    d["primaryLanguage"]["name"].as_str(),
                    serde_json::to_string(&topics)?,
                    d["stargazerCount"].as_i64(),
                    now
                ],
            )?;
        }
    }
    Ok(())
}
