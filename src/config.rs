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
    /// 레포 → `큰분야/세부분야` 1~2개
    #[serde(default)]
    pub repos: HashMap<String, Vec<String>>,
    #[serde(default)]
    pub owner_defaults: HashMap<String, Vec<String>>,
}

/// 1단계 분야. 레포는 그 아래 2단계 분야(subs)에 속한다.
#[derive(Debug, Deserialize)]
pub struct FieldDef {
    pub key: String,
    pub name: Localized,
    pub desc: Localized,
    /// 화면 검색용 키워드 (언어 무관)
    #[serde(default)]
    pub keywords: Vec<String>,
    pub subs: Vec<SubFieldDef>,
}

#[derive(Debug, Deserialize)]
pub struct SubFieldDef {
    pub key: String,
    pub name: Localized,
    pub desc: Localized,
    #[serde(default)]
    pub keywords: Vec<String>,
    /// 분류가 없는 레포를 GitHub 토픽으로 추정할 때 쓴다.
    #[serde(default)]
    pub topics: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct EcosystemDef {
    pub key: String,
    pub name: Localized,
    #[serde(default)]
    pub owners: Vec<String>,
}

pub const UNCLASSIFIED: &str = "other/unclassified";
/// 화면이 지원하는 언어. web/index.html의 LANGS와 맞춘다.
pub const LANGS: &[&str] = &["ko", "en"];

impl FieldsFile {
    /// 레포의 세부 분야 `큰분야/세부분야` (최대 2개). repos 지정 → owner 기본값 → 토픽 추정 → 미분류 순서.
    pub fn fields_of(&self, repo: &str, topics: &[String]) -> Vec<String> {
        if let Some(f) = self.repos.get(repo) {
            return f.clone();
        }
        let owner = repo.split('/').next().unwrap_or_default();
        if let Some(f) = self.owner_defaults.get(owner) {
            return f.clone();
        }
        let mut scored: Vec<(usize, String)> = self
            .fields
            .iter()
            .flat_map(|f| f.subs.iter().map(move |s| (f, s)))
            .map(|(f, s)| (s.topics.iter().filter(|t| topics.contains(t)).count(), format!("{}/{}", f.key, s.key)))
            .filter(|(n, _)| *n > 0)
            .collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0));
        let picked: Vec<String> = scored.into_iter().take(2).map(|(_, k)| k).collect();
        if picked.is_empty() { vec![UNCLASSIFIED.into()] } else { picked }
    }

    pub fn ecosystem_of(&self, repo: &str) -> &str {
        let owner = repo.split('/').next().unwrap_or_default();
        self.ecosystems
            .iter()
            .find(|e| e.owners.iter().any(|o| o.eq_ignore_ascii_case(owner)))
            .map_or("community", |e| e.key.as_str())
    }

    fn validate(&self) -> Result<()> {
        let keys: Vec<String> =
            self.fields.iter().flat_map(|f| f.subs.iter().map(move |s| format!("{}/{}", f.key, s.key))).collect();
        anyhow::ensure!(keys.iter().any(|k| k == UNCLASSIFIED), "fields.yml에 {UNCLASSIFIED} 분야가 있어야 합니다");
        for (repo, fs) in self.repos.iter().chain(self.owner_defaults.iter()) {
            anyhow::ensure!((1..=2).contains(&fs.len()), "{repo}: 분야는 1~2개여야 합니다");
            for f in fs {
                anyhow::ensure!(keys.contains(f), "{repo}: 없는 세부 분야 {f} (큰분야/세부분야 형식)");
            }
        }
        anyhow::ensure!(self.ecosystems.iter().any(|e| e.key == "community"), "fields.yml에 community 생태계가 있어야 합니다");

        // 이름·설명은 화면 언어마다 하나씩 있어야 한다. YAML 흐름 매핑({ ko: …, en: … })에서 값에
        // 쉼표가 있는데 따옴표를 빠뜨리면 값이 잘리고 엉뚱한 키가 생기므로 여기서 잡는다.
        let mut texts: Vec<(String, &Localized)> = Vec::new();
        for f in &self.fields {
            texts.push((format!("{} name", f.key), &f.name));
            texts.push((format!("{} desc", f.key), &f.desc));
            for sf in &f.subs {
                texts.push((format!("{}/{} name", f.key, sf.key), &sf.name));
                texts.push((format!("{}/{} desc", f.key, sf.key), &sf.desc));
            }
        }
        for e in &self.ecosystems {
            texts.push((format!("{} name", e.key), &e.name));
        }
        for (what, loc) in texts {
            let langs: Vec<&str> = loc.keys().map(String::as_str).collect();
            anyhow::ensure!(
                langs.iter().all(|l| LANGS.contains(l)) && LANGS.iter().all(|l| langs.contains(l)),
                "fields.yml {what}: 언어 키가 {LANGS:?}여야 하는데 {langs:?}입니다 (쉼표가 든 값은 따옴표로 감싸세요)"
            );
            anyhow::ensure!(loc.values().all(|v| !v.trim().is_empty()), "fields.yml {what}: 빈 값이 있습니다");
        }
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

#[cfg(test)]
mod tests {
    #[test]
    fn fields_yml_is_valid() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fields.yml");
        let f = super::load_fields(&path).expect("fields.yml이 올바라야 합니다");
        assert!(f.fields.iter().all(|f| !f.subs.is_empty()));
    }

    #[test]
    fn comma_in_unquoted_value_is_caught() {
        let yaml = r#"
fields:
  - key: other
    name: { ko: 기타, en: Other }
    desc: { ko: 가, 나, en: A }
    subs:
      - key: unclassified
        name: { ko: 미분류, en: Unclassified }
        desc: { ko: 미분류, en: Unclassified }
ecosystems:
  - key: community
    name: { ko: 커뮤니티, en: Community }
"#;
        let parsed: Result<super::FieldsFile, _> = serde_yaml::from_str(yaml);
        let ok = parsed.map(|f| f.validate().is_ok()).unwrap_or(false);
        assert!(!ok, "쉼표 때문에 잘린 값을 잡아야 합니다");
    }
}
