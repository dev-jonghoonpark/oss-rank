//! GitHub GraphQL 클라이언트. 재시도와 rate limit 대기를 처리한다.

use anyhow::{Context, Result, anyhow, bail};
use chrono::{DateTime, Utc};
use reqwest::blocking::Client;
use serde_json::{Value, json};
use std::process::Command;
use std::thread::sleep;
use std::time::Duration;

const ENDPOINT: &str = "https://api.github.com/graphql";
const MAX_ATTEMPTS: u32 = 6;
/// 남은 포인트가 이 값보다 적으면 리셋 시각까지 기다린다.
const RATE_LIMIT_FLOOR: i64 = 100;

pub struct Gh {
    client: Client,
    token: String,
}

impl Gh {
    pub fn new() -> Result<Self> {
        let token = match std::env::var("GITHUB_TOKEN") {
            Ok(t) if !t.is_empty() => t,
            _ => {
                let out = Command::new("gh")
                    .args(["auth", "token"])
                    .output()
                    .context("GITHUB_TOKEN이 없고 gh CLI도 실행할 수 없습니다")?;
                if !out.status.success() {
                    bail!("GITHUB_TOKEN이 없고 `gh auth token`도 실패했습니다");
                }
                String::from_utf8(out.stdout)?.trim().to_string()
            }
        };
        let client = Client::builder()
            .user_agent("oss-rank")
            .timeout(Duration::from_secs(90))
            .build()?;
        Ok(Self { client, token })
    }

    /// GraphQL 쿼리를 실행하고 `data`를 돌려준다.
    /// 일부 필드만 실패한 경우(예: 없는 사용자)는 경고만 남기고 data를 돌려준다.
    pub fn query(&self, query: &str, variables: Value) -> Result<Value> {
        let body = json!({ "query": query, "variables": variables });
        let mut last_err = anyhow!("요청을 보내지 못했습니다");

        for attempt in 0..MAX_ATTEMPTS {
            if attempt > 0 {
                let wait = 2u64.pow(attempt).min(60);
                eprintln!("  재시도 {attempt}/{MAX_ATTEMPTS} ({wait}초 후)");
                sleep(Duration::from_secs(wait));
            }

            let resp = match self
                .client
                .post(ENDPOINT)
                .bearer_auth(&self.token)
                .json(&body)
                .send()
            {
                Ok(r) => r,
                Err(e) => {
                    last_err = e.into();
                    continue;
                }
            };

            let status = resp.status();
            if status.is_server_error() {
                last_err = anyhow!("GitHub 서버 오류: {status}");
                continue;
            }
            if status.as_u16() == 403 || status.as_u16() == 429 {
                // secondary rate limit. retry-after가 있으면 그만큼 기다린다.
                let wait = resp
                    .headers()
                    .get("retry-after")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(60);
                eprintln!("  rate limit({status}), {wait}초 대기");
                sleep(Duration::from_secs(wait));
                last_err = anyhow!("rate limit: {status}");
                continue;
            }
            if !status.is_success() {
                let text = resp.text().unwrap_or_default();
                bail!("GitHub API 오류 {status}: {text}");
            }

            let v: Value = resp.json().context("응답 JSON 파싱 실패")?;
            let data = v.get("data").cloned().unwrap_or(Value::Null);

            if let Some(errors) = v.get("errors").and_then(|e| e.as_array()) {
                let serious: Vec<&Value> = errors
                    .iter()
                    .filter(|e| e.get("type").and_then(|t| t.as_str()) != Some("NOT_FOUND"))
                    .collect();
                if data.is_null() {
                    // 큰 페이지에서 가끔 나는 일시적 오류는 재시도한다.
                    last_err = anyhow!("GraphQL 오류: {}", Value::from(errors.clone()));
                    continue;
                }
                for e in serious {
                    eprintln!("  경고: {}", e.get("message").unwrap_or(e));
                }
            }

            self.respect_rate_limit(&data);
            return Ok(data);
        }
        Err(last_err)
    }

    fn respect_rate_limit(&self, data: &Value) {
        let Some(rl) = data.get("rateLimit") else { return };
        let remaining = rl.get("remaining").and_then(|r| r.as_i64()).unwrap_or(i64::MAX);
        if remaining >= RATE_LIMIT_FLOOR {
            return;
        }
        let reset = rl
            .get("resetAt")
            .and_then(|r| r.as_str())
            .and_then(|s| s.parse::<DateTime<Utc>>().ok());
        if let Some(reset) = reset {
            let secs = (reset - Utc::now()).num_seconds().max(0) as u64 + 5;
            eprintln!("  rate limit 잔여 {remaining}, {secs}초 대기");
            sleep(Duration::from_secs(secs));
        }
    }
}
