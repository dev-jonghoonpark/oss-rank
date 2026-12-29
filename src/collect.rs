//! 레포별 기여 수집. PR 방식과 커밋 방식 두 가지.

use crate::config::{Mode, ReposFile, SAMPLE_REPO_PATTERN};
use crate::github::Gh;
use anyhow::{Context, Result, bail};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use regex::Regex;
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};

/// 수집 대상 레포 하나 (조직 항목은 레포 목록으로 펼친 뒤).
#[derive(Debug, Clone)]
pub struct Target {
    pub repo: String,
    pub category: String,
    /// None이면 처음 수집할 때 자동 판별한다.
    pub mode: Option<Mode>,
    pub merged_label: Option<String>,
    pub backfill_since: NaiveDate,
}

#[derive(Clone, Copy)]
pub struct Options {
    /// 마지막 수집 시점 대신 이 날짜부터 다시 받는다.
    pub since: Option<NaiveDate>,
    /// 레포당 최대 페이지 수 (테스트용).
    pub max_pages: Option<u32>,
    /// 이 시각이 지나면 페이지 사이에서 멈추고 위치를 저장한다. 다음 실행이 그 자리부터 이어 받는다.
    pub deadline: Option<std::time::Instant>,
}

/// 한 번에 받을 건수. 큰 레포에서 GitHub 서버가 시간 초과로 실패하면 반씩 줄인다.
const MAX_PAGE: u32 = 100;
const MIN_PAGE: u32 = 10;

fn past(deadline: Option<std::time::Instant>) -> bool {
    deadline.is_some_and(|d| std::time::Instant::now() >= d)
}

const ORG_REPOS_QUERY: &str = r#"
query($org: String!, $after: String) {
  rateLimit { remaining resetAt }
  organization(login: $org) {
    repositories(first: 100, after: $after, isFork: false, orderBy: {field: STARGAZERS, direction: DESC}) {
      pageInfo { hasNextPage endCursor }
      nodes {
        nameWithOwner isArchived isMirror stargazerCount licenseInfo { spdxId }
        merged: pullRequests(states: MERGED) { totalCount }
        closed: pullRequests(states: CLOSED) { totalCount }
      }
    }
  }
}"#;

/// 닫힌 PR 중 머지된 비율이 절반 미만이면 커밋 방식으로 센다.
/// Spring, Spark, Node처럼 명령줄로 반영하고 PR은 닫기만 하는 프로젝트가 많기 때문이다.
fn mode_from_counts(merged: u64, closed: u64) -> Mode {
    if merged * 2 >= merged + closed && merged > 0 { Mode::Pr } else { Mode::Commit }
}

/// repos.yml의 레포와 조직을 수집 대상 목록으로 펼친다.
pub fn expand_targets(gh: &Gh, cfg: &ReposFile) -> Result<Vec<Target>> {
    let mut targets: Vec<Target> = cfg
        .repos
        .iter()
        .map(|r| Target {
            repo: r.repo.clone(),
            category: r.category.clone().unwrap_or_default(),
            mode: if r.merged_label.is_some() { Some(Mode::Pr) } else { r.mode },
            merged_label: r.merged_label.clone(),
            backfill_since: r.backfill_since.unwrap_or(cfg.defaults.backfill_since),
        })
        .collect();
    let sample_re = Regex::new(SAMPLE_REPO_PATTERN).unwrap();

    for org in &cfg.orgs {
        let mut after: Option<String> = None;
        let mut added = 0;
        'pages: loop {
            let data = gh.query(ORG_REPOS_QUERY, json!({ "org": org.org, "after": after }))?;
            let conn = &data["organization"]["repositories"];
            let Some(nodes) = conn["nodes"].as_array() else {
                bail!("조직 {}을(를) 찾을 수 없습니다", org.org);
            };
            for n in nodes {
                let stars = n["stargazerCount"].as_u64().unwrap_or(0);
                if stars < org.min_stars {
                    break 'pages; // 스타 순 정렬이므로 이후는 모두 기준 미달
                }
                let name = n["nameWithOwner"].as_str().unwrap_or_default().to_string();
                let licensed = n["licenseInfo"]["spdxId"]
                    .as_str()
                    .is_some(); // 여러 라이선스를 쓰면 NOASSERTION으로 나오므로 그것도 인정한다
                let merged = n["merged"]["totalCount"].as_u64().unwrap_or(0);
                let closed = n["closed"]["totalCount"].as_u64().unwrap_or(0);
                // PR이 한 건도 없는 레포는 본체 레포에서 코드를 복사해 오는 미러다 (kubernetes/client-go 등).
                // 세면 본체와 같은 기여가 두 번 집계된다.
                let is_mirror = n["isMirror"].as_bool() == Some(true) || merged + closed == 0;
                if n["isArchived"].as_bool() == Some(true)
                    || is_mirror
                    || sample_re.is_match(&name)
                    || !licensed
                    || org.exclude.contains(&name)
                    || targets.iter().any(|t| t.repo == name)
                {
                    continue;
                }
                targets.push(Target {
                    repo: name,
                    category: org.category.clone().unwrap_or_default(),
                    mode: Some(mode_from_counts(merged, closed)),
                    merged_label: None,
                    backfill_since: cfg.defaults.backfill_since,
                });
                added += 1;
            }
            if conn["pageInfo"]["hasNextPage"].as_bool() != Some(true) {
                break;
            }
            after = conn["pageInfo"]["endCursor"].as_str().map(String::from);
        }
        eprintln!("조직 {}: 레포 {added}개 (스타 {} 이상)", org.org, org.min_stars);
    }
    Ok(targets)
}

pub fn collect(gh: &Gh, conn: &mut Connection, t: &Target, opts: &Options) -> Result<()> {
    // 지난 실행이 시간 제한으로 멈췄으면 그 자리부터 같은 조건으로 이어 받는다
    let resume: Option<(String, String, String)> = conn
        .query_row(
            "SELECT resume_cursor, resume_cutoff, resume_started FROM repos WHERE name = ?1 AND resume_cursor IS NOT NULL",
            [&t.repo],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let started = match &resume {
        Some((_, _, s)) => s.parse().unwrap_or_else(|_| Utc::now()),
        None => Utc::now(),
    };
    let (owner, name) = t
        .repo
        .split_once('/')
        .with_context(|| format!("레포 이름은 owner/name 형식이어야 합니다: {}", t.repo))?;

    let backfill: DateTime<Utc> = t.backfill_since.and_hms_opt(0, 0, 0).unwrap().and_utc();
    let last_synced: Option<DateTime<Utc>> = conn
        .query_row("SELECT last_synced_at FROM repos WHERE name = ?1", [&t.repo], |r| {
            r.get::<_, Option<String>>(0)
        })
        .optional()?
        .flatten()
        .and_then(|s| s.parse().ok());

    // 이틀 겹쳐 받아서 수집 사이의 경계에서 빠지는 것이 없게 한다.
    let cutoff = match (opts.since, last_synced) {
        (Some(d), _) => d.and_hms_opt(0, 0, 0).unwrap().and_utc(),
        (None, Some(ts)) => (ts - Duration::days(2)).max(backfill),
        (None, None) => backfill,
    };

    let mode = resolve_mode(gh, conn, t, owner, name, last_synced.is_some() || resume.is_some())?;
    // 수집 방식이 바뀌었으면(예: Kotlin을 pr → commit) 예전 방식의 기록과 섞이지 않게 지우고 처음부터 다시 받는다
    let stored: Option<String> = conn
        .query_row("SELECT mode FROM repos WHERE name = ?1 AND last_synced_at IS NOT NULL", [&t.repo], |r| r.get(0))
        .optional()?;
    let cutoff = match stored.as_deref().and_then(Mode::parse) {
        Some(old) if old != mode && resume.is_none() => {
            let n = conn.execute("DELETE FROM contributions WHERE repo = ?1", [&t.repo])?;
            eprintln!("{}: 수집 방식이 {} → {}로 바뀌어 기존 {n}건을 지우고 {} 이후를 다시 받습니다", t.repo, old.as_str(), mode.as_str(), backfill.format("%Y-%m-%d"));
            backfill
        }
        _ => cutoff,
    };
    let (cutoff, start_after) = match &resume {
        Some((cursor, c, _)) => (c.parse().unwrap_or(cutoff), Some(cursor.clone())),
        None => (cutoff, None),
    };
    if start_after.is_some() {
        eprintln!("{}: 지난번 멈춘 자리부터 이어 받습니다 ({} 이후)", t.repo, cutoff.format("%Y-%m-%d"));
    }
    conn.execute(
        "INSERT INTO repos (name, category, mode) VALUES (?1, ?2, ?3)
         ON CONFLICT(name) DO UPDATE SET category = excluded.category, mode = excluded.mode, active = 1",
        params![t.repo, t.category, mode.as_str()],
    )?;

    let (count, paused_at) = match mode {
        Mode::Pr => collect_prs(gh, conn, t, owner, name, cutoff, backfill, opts, start_after)?,
        Mode::Commit => collect_commits(gh, conn, t, owner, name, cutoff, opts, start_after)?,
    };

    if let Some(cursor) = paused_at {
        conn.execute(
            "UPDATE repos SET resume_cursor = ?2, resume_cutoff = ?3, resume_started = ?4 WHERE name = ?1",
            params![t.repo, cursor, cutoff.to_rfc3339(), started.to_rfc3339()],
        )?;
        eprintln!("{}: 시간 제한으로 {count}건까지 받고 멈춤 — 다음 실행에서 이어 받습니다", t.repo);
        return Ok(());
    }
    // 다 받았으면 수집을 시작한 시각을 기록한다 (다음 증분 수집이 그때부터 받는다)
    conn.execute(
        "UPDATE repos SET last_synced_at = ?2, resume_cursor = NULL, resume_cutoff = NULL, resume_started = NULL WHERE name = ?1",
        params![t.repo, started.to_rfc3339()],
    )?;
    eprintln!("{}: {count}건 저장 ({} 방식, {} 이후)", t.repo, mode.as_str(), cutoff.format("%Y-%m-%d"));
    Ok(())
}

const MODE_QUERY: &str = r#"
query($owner: String!, $name: String!) {
  rateLimit { remaining resetAt }
  repository(owner: $owner, name: $name) {
    merged: pullRequests(states: MERGED) { totalCount }
    closed: pullRequests(states: CLOSED) { totalCount }
  }
}"#;

/// 설정에 수집 방식이 없으면 판별한다. 이미 수집한 레포는 방식이 바뀌지 않게 저장된 값을 쓴다.
fn resolve_mode(gh: &Gh, conn: &Connection, t: &Target, owner: &str, name: &str, synced: bool) -> Result<Mode> {
    if let Some(m) = t.mode {
        return Ok(m);
    }
    if synced {
        let stored: Option<String> =
            conn.query_row("SELECT mode FROM repos WHERE name = ?1", [&t.repo], |r| r.get(0)).optional()?;
        if let Some(m) = stored.as_deref().and_then(Mode::parse) {
            return Ok(m);
        }
    }
    let data = gh.query(MODE_QUERY, json!({ "owner": owner, "name": name }))?;
    let repo = &data["repository"];
    if repo.is_null() {
        bail!("레포 {}을(를) 찾을 수 없습니다", t.repo);
    }
    let merged = repo["merged"]["totalCount"].as_u64().unwrap_or(0);
    let closed = repo["closed"]["totalCount"].as_u64().unwrap_or(0);
    let mode = mode_from_counts(merged, closed);
    eprintln!("{}: 머지 {merged} / 닫힘 {closed} → {} 방식", t.repo, mode.as_str());
    Ok(mode)
}

const PR_QUERY: &str = r#"
query($owner: String!, $name: String!, $after: String, $states: [PullRequestState!], $labels: [String!], $first: Int!) {
  rateLimit { remaining resetAt }
  repository(owner: $owner, name: $name) {
    owner { __typename }
    defaultBranchRef { name }
    pullRequests(first: $first, after: $after, states: $states, labels: $labels,
                 orderBy: {field: UPDATED_AT, direction: DESC}) {
      pageInfo { hasNextPage endCursor }
      nodes {
        number title url updatedAt mergedAt closedAt authorAssociation baseRefName
        author { __typename login }
        mergedBy { login }
        reviews(states: APPROVED, first: 10) { nodes { author { login } } }
      }
    }
  }
}"#;

#[allow(clippy::too_many_arguments)]
fn collect_prs(
    gh: &Gh,
    conn: &mut Connection,
    t: &Target,
    owner: &str,
    name: &str,
    cutoff: DateTime<Utc>,
    backfill: DateTime<Utc>,
    opts: &Options,
    start_after: Option<String>,
) -> Result<(usize, Option<String>)> {
    // OpenJDK처럼 라벨로 반영 여부를 표시하는 레포는 닫힌 PR 중 그 라벨이 붙은 것을 받는다.
    let (states, labels) = match &t.merged_label {
        Some(label) => (json!(["CLOSED"]), json!([label])),
        None => (json!(["MERGED"]), Value::Null),
    };

    let mut after: Option<String> = start_after;
    let mut saved = 0;
    let mut page = 0;
    let mut first = MAX_PAGE;
    loop {
        page += 1;
        let data = match gh.query(
            PR_QUERY,
            json!({ "owner": owner, "name": name, "after": after, "states": states, "labels": labels, "first": first }),
        ) {
            Ok(d) => d,
            Err(e) if first > MIN_PAGE => {
                first /= 2;
                eprintln!("  {}: 조회 실패 ({e:#}) — 한 번에 {first}건씩으로 줄여 다시 받습니다", t.repo);
                page -= 1;
                continue;
            }
            Err(e) => return Err(e),
        };
        let repo = &data["repository"];
        if repo.is_null() {
            bail!("레포 {}을(를) 찾을 수 없습니다", t.repo);
        }
        let default_branch = repo["defaultBranchRef"]["name"].as_str().unwrap_or("main").to_string();
        if page == 1 {
            conn.execute(
                "UPDATE repos SET owner_type = ?2, default_branch = ?3 WHERE name = ?1",
                params![t.repo, repo["owner"]["__typename"].as_str(), default_branch],
            )?;
        }

        let prs = &repo["pullRequests"];
        let nodes = prs["nodes"].as_array().cloned().unwrap_or_default();
        let mut reached_cutoff = false;

        let tx = conn.transaction()?;
        for pr in &nodes {
            let updated: DateTime<Utc> = pr["updatedAt"].as_str().unwrap_or_default().parse()?;
            if updated < cutoff {
                reached_cutoff = true;
                break;
            }
            // 백포트처럼 기본 브랜치가 아닌 곳에 머지된 PR은 세지 않는다 (중복 집계 방지).
            if pr["baseRefName"].as_str() != Some(default_branch.as_str()) {
                continue;
            }
            let merged_at = if t.merged_label.is_some() { &pr["closedAt"] } else { &pr["mergedAt"] };
            let Some(merged_at) = merged_at.as_str() else { continue };
            let merged: DateTime<Utc> = merged_at.parse()?;
            if merged < backfill {
                continue;
            }
            let Some(login) = pr["author"]["login"].as_str() else {
                continue; // 탈퇴한 계정(ghost)
            };
            let approved_by_other = pr["reviews"]["nodes"].as_array().is_some_and(|rs| {
                rs.iter().any(|r| r["author"]["login"].as_str().is_some_and(|a| !a.eq_ignore_ascii_case(login)))
            });
            tx.execute(
                "INSERT OR REPLACE INTO contributions
                   (repo, kind, ext_id, url, title, author_login, author_name, author_email,
                    author_type, association, merged_by, approved_by_other, merged_at)
                 VALUES (?1, 'pr', ?2, ?3, ?4, ?5, NULL, NULL, ?6, ?7, ?8, ?9, ?10)",
                params![
                    t.repo,
                    pr["number"].as_i64().unwrap_or_default().to_string(),
                    pr["url"].as_str(),
                    pr["title"].as_str(),
                    login,
                    pr["author"]["__typename"].as_str(),
                    pr["authorAssociation"].as_str(),
                    pr["mergedBy"]["login"].as_str(),
                    approved_by_other,
                    merged.to_rfc3339(),
                ],
            )?;
            saved += 1;
        }
        tx.commit()?;

        let has_next = prs["pageInfo"]["hasNextPage"].as_bool() == Some(true);
        if reached_cutoff || !has_next || opts.max_pages.is_some_and(|m| page >= m) {
            break;
        }
        after = prs["pageInfo"]["endCursor"].as_str().map(String::from);
        if past(opts.deadline) {
            return Ok((saved, after));
        }
        if page % 10 == 0 {
            eprintln!("  {}: {page}페이지, {saved}건", t.repo);
        }
    }
    Ok((saved, None))
}

const COMMIT_QUERY: &str = r#"
query($owner: String!, $name: String!, $after: String, $since: GitTimestamp, $first: Int!) {
  rateLimit { remaining resetAt }
  repository(owner: $owner, name: $name) {
    owner { __typename }
    defaultBranchRef {
      name
      target {
        ... on Commit {
          history(first: $first, after: $after, since: $since) {
            pageInfo { hasNextPage endCursor }
            nodes {
              oid url messageHeadline committedDate
              parents { totalCount }
              author { name email user { login } }
            }
          }
        }
      }
    }
  }
}"#;

fn collect_commits(
    gh: &Gh,
    conn: &mut Connection,
    t: &Target,
    owner: &str,
    name: &str,
    cutoff: DateTime<Utc>,
    opts: &Options,
    start_after: Option<String>,
) -> Result<(usize, Option<String>)> {
    let mut after: Option<String> = start_after;
    let mut saved = 0;
    let mut page = 0;
    let mut first = MAX_PAGE;
    loop {
        page += 1;
        let data = match gh.query(
            COMMIT_QUERY,
            json!({ "owner": owner, "name": name, "after": after, "since": cutoff.to_rfc3339(), "first": first }),
        ) {
            Ok(d) => d,
            Err(e) if first > MIN_PAGE => {
                first /= 2;
                eprintln!("  {}: 조회 실패 ({e:#}) — 한 번에 {first}건씩으로 줄여 다시 받습니다", t.repo);
                page -= 1;
                continue;
            }
            Err(e) => return Err(e),
        };
        let repo = &data["repository"];
        if repo.is_null() {
            bail!("레포 {}을(를) 찾을 수 없습니다", t.repo);
        }
        if page == 1 {
            conn.execute(
                "UPDATE repos SET owner_type = ?2, default_branch = ?3 WHERE name = ?1",
                params![t.repo, repo["owner"]["__typename"].as_str(), repo["defaultBranchRef"]["name"].as_str()],
            )?;
        }
        let history = &repo["defaultBranchRef"]["target"]["history"];
        let nodes = history["nodes"].as_array().cloned().unwrap_or_default();

        let tx = conn.transaction()?;
        for c in &nodes {
            // merge 커밋은 브랜치를 합친 기록일 뿐 기여가 아니다.
            if c["parents"]["totalCount"].as_i64().unwrap_or(1) > 1 {
                continue;
            }
            let email = c["author"]["email"].as_str().map(|e| e.trim().to_lowercase());
            let login = c["author"]["user"]["login"].as_str();
            if email.is_none() && login.is_none() {
                continue;
            }
            let committed: DateTime<Utc> = c["committedDate"].as_str().unwrap_or_default().parse()?;
            tx.execute(
                "INSERT OR REPLACE INTO contributions
                   (repo, kind, ext_id, url, title, author_login, author_name, author_email,
                    author_type, association, merged_by, merged_at)
                 VALUES (?1, 'commit', ?2, ?3, ?4, ?5, ?6, ?7, NULL, NULL, NULL, ?8)",
                params![
                    t.repo,
                    c["oid"].as_str(),
                    c["url"].as_str(),
                    c["messageHeadline"].as_str().unwrap_or_default(),
                    login,
                    c["author"]["name"].as_str(),
                    email,
                    committed.to_rfc3339(),
                ],
            )?;
            saved += 1;
        }
        tx.commit()?;

        let has_next = history["pageInfo"]["hasNextPage"].as_bool() == Some(true);
        if !has_next || opts.max_pages.is_some_and(|m| page >= m) {
            break;
        }
        after = history["pageInfo"]["endCursor"].as_str().map(String::from);
        if past(opts.deadline) {
            return Ok((saved, after));
        }
        if page % 10 == 0 {
            eprintln!("  {}: {page}페이지, {saved}건", t.repo);
        }
    }
    Ok((saved, None))
}
