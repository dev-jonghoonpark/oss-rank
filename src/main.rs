mod build;
mod collect;
mod config;
mod country;
mod db;
mod github;
mod meta;
mod pages;
mod users;

use anyhow::{Result, bail};
use chrono::NaiveDate;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// 오픈소스 기여자 랭킹: 등록된 레포에 반영된 기여만 센다.
#[derive(Parser)]
struct Cli {
    /// SQLite 파일 경로
    #[arg(long, default_value = "state/oss-rank.db", global = true)]
    db: PathBuf,
    /// 레포 목록
    #[arg(long, default_value = "repos.yml", global = true)]
    repos: PathBuf,
    /// 분야·생태계 정의와 레포별 분야
    #[arg(long, default_value = "fields.yml", global = true)]
    fields: PathBuf,
    /// 사용자 국가 지정·제외 목록
    #[arg(long, default_value = "users.yml", global = true)]
    users: PathBuf,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// 레포별 기여를 수집한다 (증분).
    Collect {
        /// 이 레포만 수집한다 (여러 번 지정 가능). 조직 펼치기를 건너뛴다.
        #[arg(long = "repo")]
        only: Vec<String>,
        /// 마지막 수집 시점 대신 이 날짜(YYYY-MM-DD)부터 다시 받는다.
        #[arg(long)]
        since: Option<NaiveDate>,
        /// 레포당 최대 페이지 수 (테스트용, 1페이지 = 100건)
        #[arg(long)]
        max_pages: Option<u32>,
        /// 이 시간(분)이 지나면 새 레포 수집을 시작하지 않는다. 남은 레포는 다음 실행에서 받는다.
        #[arg(long)]
        budget_minutes: Option<u64>,
    },
    /// 기여자 GitHub 프로필(location 등)을 갱신한다.
    Profiles,
    /// login 없는 커밋 이메일이 GitHub 계정에 연동됐는지 확인한다.
    Relink,
    /// 레포 설명·주 언어·토픽을 갱신한다.
    Meta,
    /// repos.yml(조직 포함)에서 펼친 수집 대상 레포 목록을 출력한다.
    Targets,
    /// 집계해서 정적 사이트를 만든다.
    Build {
        #[arg(long, default_value = "site")]
        out: PathBuf,
    },
    /// collect → relink → profiles → build를 차례로 실행한다 (매일 실행용).
    Run {
        #[arg(long, default_value = "site")]
        out: PathBuf,
        #[arg(long)]
        budget_minutes: Option<u64>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut conn = db::open(&cli.db)?;

    match cli.cmd {
        Cmd::Collect { only, since, max_pages, budget_minutes } => {
            let gh = github::Gh::new()?;
            let opts = collect::Options { since, max_pages, deadline: None };
            let failed = collect_all(&gh, &mut conn, &cli.repos, &only, &opts, budget_minutes)?;
            if !failed.is_empty() {
                bail!("{}개 레포 수집 실패: {}", failed.len(), failed.join(", "));
            }
        }
        Cmd::Profiles => users::refresh_profiles(&github::Gh::new()?, &conn)?,
        Cmd::Relink => users::relink_emails(&github::Gh::new()?, &conn)?,
        Cmd::Meta => {
            let gh = github::Gh::new()?;
            let targets = collect::expand_targets(&gh, &config::load_repos(&cli.repos)?)?;
            meta::refresh(&gh, &conn, &targets.iter().map(|t| t.repo.clone()).collect::<Vec<_>>())?;
        }
        Cmd::Targets => {
            let gh = github::Gh::new()?;
            for t in collect::expand_targets(&gh, &config::load_repos(&cli.repos)?)? {
                println!("{}", t.repo);
            }
        }
        Cmd::Build { out } => {
            let since = config::load_repos(&cli.repos)?.defaults.backfill_since;
            build::build(&conn, &config::load_users(&cli.users)?, &config::load_fields(&cli.fields)?, since, &out)?
        }
        Cmd::Run { out, budget_minutes } => {
            let gh = github::Gh::new()?;
            let opts = collect::Options { since: None, max_pages: None, deadline: None };
            // 몇 개 레포가 실패해도 나머지로 사이트는 갱신한다. 실패한 레포는 다음 실행에서 그 자리부터 다시 받는다.
            let failed = collect_all(&gh, &mut conn, &cli.repos, &[], &opts, budget_minutes)?;
            users::relink_emails(&gh, &conn)?;
            users::refresh_profiles(&gh, &conn)?;
            let names: Vec<String> = conn
                .prepare("SELECT name FROM repos")?
                .query_map([], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()?;
            meta::refresh(&gh, &conn, &names)?;
            let since = config::load_repos(&cli.repos)?.defaults.backfill_since;
            build::build(&conn, &config::load_users(&cli.users)?, &config::load_fields(&cli.fields)?, since, &out)?;
            for repo in &failed {
                // GitHub Actions 화면에 경고로 보인다
                println!("::warning title=수집 실패::{repo} 수집이 실패했습니다. 다음 실행에서 다시 받습니다.");
            }
        }
    }
    Ok(())
}

fn collect_all(
    gh: &github::Gh,
    conn: &mut rusqlite::Connection,
    repos_path: &std::path::Path,
    only: &[String],
    opts: &collect::Options,
    budget_minutes: Option<u64>,
) -> Result<Vec<String>> {
    let started = std::time::Instant::now();
    // 시간 제한이 있으면 큰 레포도 페이지 사이에서 멈추고 다음 실행에서 이어 받는다
    let opts = &collect::Options { deadline: budget_minutes.map(|b| started + std::time::Duration::from_secs(b * 60)), ..*opts };
    let cfg = config::load_repos(repos_path)?;
    let mut targets = collect::expand_targets(gh, &cfg)?;
    if only.is_empty() {
        // 전체 수집일 때만 목록에서 빠진 레포를 비활성으로 표시한다 (집계에서 빠진다).
        let names: std::collections::HashSet<&str> = targets.iter().map(|t| t.repo.as_str()).collect();
        let existing: Vec<String> =
            conn.prepare("SELECT name FROM repos")?.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        for name in existing {
            let active = names.contains(name.as_str());
            conn.execute("UPDATE repos SET active = ?2 WHERE name = ?1", rusqlite::params![name, active])?;
            if !active {
                eprintln!("{name}: repos.yml에서 빠져 집계에서 제외합니다");
            }
        }
    }
    if !only.is_empty() {
        targets.retain(|t| only.contains(&t.repo));
        if targets.len() != only.len() {
            let found: Vec<&str> = targets.iter().map(|t| t.repo.as_str()).collect();
            bail!("repos.yml(조직 포함)에 없는 레포가 있습니다. 요청: {only:?}, 찾음: {found:?}");
        }
    }

    // 이미 수집한 레포(증분이라 빠름)를 먼저, 처음 받는 레포(소급 수집)를 나중에 한다.
    // 시간 제한에 걸려도 기존 레포는 최신 상태를 유지한다.
    let mut synced: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    {
        let mut stmt = conn.prepare("SELECT name, last_synced_at FROM repos WHERE last_synced_at IS NOT NULL")?;
        for row in stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
            let (n, ts) = row?;
            synced.insert(n, ts);
        }
    }
    targets.sort_by_key(|t| match synced.get(&t.repo) {
        Some(ts) => (0, ts.clone()),
        None => (1, String::new()),
    });

    eprintln!("수집 대상 {}개 (처음 수집 {}개)", targets.len(), targets.iter().filter(|t| !synced.contains_key(&t.repo)).count());
    let mut failed = Vec::new();
    for (i, t) in targets.iter().enumerate() {
        if let Some(b) = budget_minutes {
            if started.elapsed().as_secs() >= b * 60 {
                eprintln!("시간 제한 {b}분 도달: 남은 {}개 레포는 다음 실행에서 수집합니다", targets.len() - i);
                break;
            }
        }
        if let Err(e) = collect::collect(gh, conn, t, opts) {
            eprintln!("{} 수집 실패: {e:#}", t.repo);
            failed.push(t.repo.clone());
        }
    }
    // 전부 실패했다면 토큰·네트워크 문제일 테니 실행을 실패로 끝낸다
    if !failed.is_empty() && failed.len() == targets.len() {
        bail!("모든 레포 수집 실패 ({}개)", failed.len());
    }
    Ok(failed)
}
