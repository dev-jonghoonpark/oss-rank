//! repos.yml / users.yml 읽기.

use anyhow::{Context, Result};
use chrono::NaiveDate;
use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// 기본 브랜치에 머지된 PR을 센다.
    Pr,
    /// 기본 브랜치의 커밋을 센다 (메일링 리스트로 개발하는 프로젝트의 미러).
    Commit,
}

impl Mode {
    pub fn parse(s: &str) -> Option<Mode> {
        match s {
            "pr" => Some(Mode::Pr),
            "commit" => Some(Mode::Commit),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Pr => "pr",
            Mode::Commit => "commit",
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ReposFile {
    pub defaults: Defaults,
    #[serde(default)]
    pub repos: Vec<RepoEntry>,
    #[serde(default)]
    pub orgs: Vec<OrgEntry>,
}

#[derive(Debug, Deserialize)]
pub struct Defaults {
    /// 처음 수집할 때 이 날짜 이후의 기여부터 받는다.
    pub backfill_since: NaiveDate,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RepoEntry {
    pub repo: String,
    pub category: String,
    /// 생략하면 닫힌 PR 중 머지된 비율로 자동 판별한다.
    pub mode: Option<Mode>,
    /// 설정하면 "merged" 대신 이 라벨이 붙은 닫힌 PR을 반영된 것으로 본다 (OpenJDK의 `integrated`).
    pub merged_label: Option<String>,
    pub backfill_since: Option<NaiveDate>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OrgEntry {
    pub org: String,
    pub category: String,
    /// 조직 안에서 이 스타 수 이상인 레포만 포함한다.
    #[serde(default = "default_min_stars")]
    pub min_stars: u64,
    #[serde(default)]
    pub exclude: Vec<String>,
}

/// 조직 안에서 예제·학습용 레포를 거르는 이름 패턴.
pub const SAMPLE_REPO_PATTERN: &str = r"(?i)(sample|example|demo|petclinic|tutorial|guide|workshop)";

fn default_min_stars() -> u64 {
    500
}

#[derive(Debug, Default, Deserialize)]
pub struct UsersFile {
    /// location으로 판별되지 않는 사람의 국가를 직접 지정한다.
    #[serde(default)]
    pub countries: Vec<CountryOverride>,
    /// 본인이 제외를 요청한 GitHub 계정.
    #[serde(default)]
    pub exclude: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct CountryOverride {
    pub login: String,
    pub country: String,
}

pub fn load_repos(path: &Path) -> Result<ReposFile> {
    let text = std::fs::read_to_string(path).with_context(|| format!("{} 읽기 실패", path.display()))?;
    serde_yaml::from_str(&text).with_context(|| format!("{} 파싱 실패", path.display()))
}

pub fn load_users(path: &Path) -> Result<UsersFile> {
    if !path.exists() {
        return Ok(UsersFile::default());
    }
    let text = std::fs::read_to_string(path)?;
    serde_yaml::from_str(&text).with_context(|| format!("{} 파싱 실패", path.display()))
}
