//! repos.yml / users.yml 읽기.

use anyhow::{Context, Result};
use chrono::NaiveDate;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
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
    /// 예전 형식의 분류. 지금은 fields.yml을 쓰며 읽기만 하고 무시한다.
    #[serde(default)]
    pub category: Option<String>,
    /// 생략하면 닫힌 PR 중 머지된 비율로 자동 판별한다.
    pub mode: Option<Mode>,
    /// 설정하면 "merged" 대신 이 라벨이 붙은 닫힌 PR을 반영된 것으로 본다 (OpenJDK의 `integrated`).
    pub merged_label: Option<String>,
    pub backfill_since: Option<NaiveDate>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OrgEntry {
    pub org: String,
    #[serde(default)]
    pub category: Option<String>,
    /// 조직 안에서 이 스타 수 이상인 레포만 포함한다.
    #[serde(default = "default_min_stars")]
    pub min_stars: u64,
    #[serde(default)]
    pub exclude: Vec<String>,
}

/// 조직 안에서 예제·학습용 레포를 거르는 이름 패턴.
pub const SAMPLE_REPO_PATTERN: &str = r"(?i)(sample|example|demo|petclinic|tutorial|guide|workshop|training)";

fn default_min_stars() -> u64 {
    500
}

/// 언어 코드별 문자열 (`{ ko: ..., en: ... }`). 화면 언어를 늘릴 때 키만 추가하면 된다.
pub type Localized = BTreeMap<String, String>;

#[derive(Debug, Deserialize)]
pub struct FieldsFile {
    pub fields: Vec<FieldDef>,
    pub ecosystems: Vec<EcosystemDef>,
    #[serde(default)]
    pub repos: HashMap<String, Vec<String>>,
    #[serde(default)]
    pub owner_defaults: HashMap<String, Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct FieldDef {
    pub key: String,
    pub name: Localized,
    pub desc: Localized,
    #[serde(default)]
    pub topics: Vec<String>,
    /// 화면 검색용 키워드 (언어 무관)
    #[serde(default)]
    pub keywords: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct EcosystemDef {
    pub key: String,
    pub name: Localized,
    #[serde(default)]
    pub owners: Vec<String>,
}

impl FieldsFile {
    /// 레포의 분야(최대 2개). repos 지정 → owner 기본값 → 토픽 추정 → other 순서.
    pub fn fields_of(&self, repo: &str, topics: &[String]) -> Vec<String> {
        if let Some(f) = self.repos.get(repo) {
            return f.clone();
        }
        let owner = repo.split('/').next().unwrap_or_default();
        if let Some(f) = self.owner_defaults.get(owner) {
            return f.clone();
        }
        let mut scored: Vec<(usize, &str)> = self
            .fields
            .iter()
            .map(|f| (f.topics.iter().filter(|t| topics.contains(t)).count(), f.key.as_str()))
            .filter(|(n, _)| *n > 0)
            .collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0));
        let picked: Vec<String> = scored.iter().take(2).map(|(_, k)| k.to_string()).collect();
        if picked.is_empty() { vec!["other".into()] } else { picked }
    }

    pub fn ecosystem_of(&self, repo: &str) -> &str {
        let owner = repo.split('/').next().unwrap_or_default();
        self.ecosystems
            .iter()
            .find(|e| e.owners.iter().any(|o| o.eq_ignore_ascii_case(owner)))
            .map_or("community", |e| e.key.as_str())
    }

    fn validate(&self) -> Result<()> {
        let keys: Vec<&str> = self.fields.iter().map(|f| f.key.as_str()).collect();
        anyhow::ensure!(keys.contains(&"other"), "fields.yml에 other 분야가 있어야 합니다");
        for (repo, fs) in self.repos.iter().chain(self.owner_defaults.iter()) {
            anyhow::ensure!((1..=2).contains(&fs.len()), "{repo}: 분야는 1~2개여야 합니다");
            for f in fs {
                anyhow::ensure!(keys.contains(&f.as_str()), "{repo}: 없는 분야 {f}");
            }
        }
        anyhow::ensure!(self.ecosystems.iter().any(|e| e.key == "community"), "fields.yml에 community 생태계가 있어야 합니다");
        Ok(())
    }
}

pub fn load_fields(path: &Path) -> Result<FieldsFile> {
    let text = std::fs::read_to_string(path).with_context(|| format!("{} 읽기 실패", path.display()))?;
    let f: FieldsFile = serde_yaml::from_str(&text).with_context(|| format!("{} 파싱 실패", path.display()))?;
    f.validate()?;
    Ok(f)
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
