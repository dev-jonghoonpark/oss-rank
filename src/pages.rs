//! 검색 엔진이 읽을 수 있는 정적 페이지, sitemap.xml, GitHub 프로필용 위젯(SVG)을 만든다.
//!
//! 화면은 web/app.js가 그리지만, 페이지마다 같은 내용을 미리 HTML로 넣어 둔다. 자바스크립트를 실행하지 않는
//! 크롤러도 내용을 읽을 수 있고, 링크가 실제 주소(/u/아이디/ 등)라서 페이지마다 따로 색인된다.

use anyhow::Result;
use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::path::Path;

const TEMPLATE: &str = include_str!("../web/template.html");
const APP_CSS: &str = include_str!("../web/app.css");
const APP_JS: &str = include_str!("../web/app.js");
const FAVICON: &str = include_str!("../web/favicon.svg");
const OG_IMAGE: &[u8] = include_bytes!("../web/og.png");
/// README 위젯 렌더러. Vercel 함수와 같은 파일을 사이트에도 올려 위젯 만들기 미리 보기에 쓴다.
const WIDGET_RENDER: &str = include_str!("../vercel/lib/render.js");
pub const WIDGET_RENDER_PATH: &str = "assets/widget-render.js";

/// 바뀌면 브라우저가 새로 받도록 내용 해시를 붙인 주소
pub fn widget_render_url() -> String {
    format!("{WIDGET_RENDER_PATH}?v={}", short_hash(WIDGET_RENDER.as_bytes()))
}

/// 정적 페이지와 위젯을 만드는 대상: GitHub 계정과 연결되고 전체 기간 기여가 이만큼 이상인 사람.
pub const MIN_CONTRIBUTIONS_FOR_PAGE: u32 = 5;
const TOP_ON_HOME: usize = 50;
const TOP_ON_REPO: usize = 50;
const RECENT_ON_PROFILE: usize = 10;

pub struct Site {
    /// 사이트 주소, 끝에 / 포함 (https://dev-jonghoonpark.github.io/oss-rank/)
    pub url: String,
    /// 주소의 경로 부분 (/oss-rank/)
    pub base_path: String,
    pub ga_id: Option<String>,
    pub site_verification: Option<String>,
    pub generated: String,
}

impl Site {
    pub fn from_env() -> Self {
        let url = std::env::var("SITE_URL").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| {
            match std::env::var("GITHUB_REPOSITORY") {
                Ok(r) => {
                    let (owner, repo) = r.split_once('/').unwrap_or((&r, ""));
                    format!("https://{}.github.io/{}/", owner.to_lowercase(), repo)
                }
                Err(_) => "http://localhost:8000/".into(),
            }
        });
        let url = if url.ends_with('/') { url } else { format!("{url}/") };
        let base_path = url.splitn(4, '/').nth(3).map(|p| format!("/{p}")).unwrap_or_else(|| "/".into());
        let nonempty = |k: &str| std::env::var(k).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        Site {
            url,
            base_path,
            ga_id: nonempty("GA_MEASUREMENT_ID"),
            site_verification: nonempty("GOOGLE_SITE_VERIFICATION"),
            generated: chrono::Utc::now().format("%Y-%m-%d").to_string(),
        }
    }
}

pub struct PageRepo<'a> {
    pub name: &'a str,
    pub desc: Option<&'a str>,
    pub lang: Option<&'a str>,
    pub field_names: Vec<String>,
}

pub struct PageContributor<'a> {
    pub key: &'a str,
    pub login: Option<&'a str>,
    pub name: &'a str,
    pub avatar: Option<&'a str>,
    pub country: &'a str,
    pub country_name: Option<String>,
    pub c12: u32,
    pub call: u32,
    /// (repo index, 12개월, 전체)
    pub repos: Vec<(usize, u32, u32)>,
    /// (날짜, repo index, 제목, url)
    pub items: &'a [(String, usize, String, String)],
    /// 최근 12개월 기준 순위 (기여가 없으면 None)
    pub rank_global: Option<usize>,
    pub rank_country: Option<usize>,
}

impl PageContributor<'_> {
    pub fn has_page(&self) -> bool {
        self.login.is_some() && self.call >= MIN_CONTRIBUTIONS_FOR_PAGE
    }
}

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

fn num(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn short_hash(s: &[u8]) -> String {
    Sha256::digest(s).iter().take(5).map(|b| format!("{b:02x}")).collect()
}

struct Assets {
    css: String,
    js: String,
}

struct Page<'a> {
    path: &'a str,
    title: String,
    desc: String,
    body: String,
    json_ld: Option<String>,
    index: bool,
}

fn head_extra(site: &Site, json_ld: Option<&str>) -> String {
    let mut h = String::new();
    if let Some(v) = &site.site_verification {
        let _ = writeln!(h, r#"<meta name="google-site-verification" content="{}">"#, esc(v));
    }
    if let Some(id) = &site.ga_id {
        let id = esc(id);
        // 화면 전환은 app.js가 page_view로 따로 보낸다
        let _ = writeln!(
            h,
            r#"<script async src="https://www.googletagmanager.com/gtag/js?id={id}"></script>
<script>window.dataLayer = window.dataLayer || []; function gtag() {{ dataLayer.push(arguments); }} gtag('js', new Date()); gtag('config', '{id}', {{ send_page_view: false }});</script>"#
        );
    }
    if let Some(ld) = json_ld {
        let _ = writeln!(h, r#"<script type="application/ld+json">{ld}</script>"#);
    }
    h
}

fn render(site: &Site, assets: &Assets, p: &Page) -> String {
    TEMPLATE
        .replace("{{LANG}}", "en")
        .replace("{{BASE}}", &esc(&site.base_path))
        .replace("{{TITLE}}", &esc(&p.title))
        .replace("{{DESC}}", &esc(&p.desc))
        .replace("{{CANONICAL}}", &esc(&format!("{}{}", site.url, p.path)))
        .replace("{{SITE_URL}}", &esc(&site.url))
        .replace("{{ROBOTS}}", if p.index { "index, follow" } else { "noindex" })
        .replace("{{HEAD_EXTRA}}", &head_extra(site, p.json_ld.as_deref()))
        .replace("{{CSS}}", &assets.css)
        .replace("{{JS}}", &assets.js)
        .replace("{{ROUTE}}", "null")
        .replace("{{BODY}}", &p.body)
}

fn write(out: &Path, rel: &str, content: &[u8]) -> Result<()> {
    let path = out.join(rel);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, content)?;
    Ok(())
}

fn avatar_html(c: &PageContributor) -> String {
    match c.avatar {
        Some(a) => format!(r#"<img class="av" src="{}" alt="" loading="lazy">"#, esc(a)),
        None => format!(r#"<span class="av">{}</span>"#, esc(&c.name.chars().next().unwrap_or('?').to_uppercase().to_string())),
    }
}

fn contributor_row(rank: usize, c: &PageContributor, repos: &[PageRepo], count: u32) -> String {
    let mut top: Vec<&(usize, u32, u32)> = c.repos.iter().filter(|r| r.1 > 0).collect();
    top.sort_by(|a, b| b.1.cmp(&a.1));
    let top: Vec<String> = top.iter().take(2).map(|r| format!("{} {}", repos[r.0].name.split('/').nth(1).unwrap_or(""), num(r.1))).collect();
    let href = format!("u/{}/", esc(c.key));
    format!(
        r#"<a class="row" href="{href}"><span class="rank{rc}">{rank}</span>{av}<span class="who"><b>{name}</b><span>{top}</span></span><span class="score"><b>{n}</b></span></a>"#,
        rc = if rank <= 3 { format!(" r{rank}") } else { String::new() },
        av = avatar_html(c),
        name = esc(c.name),
        top = esc(&top.join(" · ")),
        n = num(count),
    )
}

/// 사이트 전체의 정적 페이지와 sitemap.xml을 쓴다.
pub fn write_all(out: &Path, site: &Site, repos: &[PageRepo], people: &[PageContributor], repo_people: &[Vec<(usize, u32)>]) -> Result<usize> {
    let css_hash = short_hash(APP_CSS.as_bytes());
    let js_hash = short_hash(APP_JS.as_bytes());
    let assets = Assets { css: format!("assets/app.{css_hash}.css"), js: format!("assets/app.{js_hash}.js") };
    let assets_dir = out.join("assets");
    if assets_dir.exists() {
        std::fs::remove_dir_all(&assets_dir)?;
    }
    write(out, &assets.css, APP_CSS.as_bytes())?;
    write(out, &assets.js, APP_JS.as_bytes())?;
    write(out, "favicon.svg", FAVICON.as_bytes())?;
    write(out, WIDGET_RENDER_PATH, WIDGET_RENDER.as_bytes())?;
    write(out, "og.png", OG_IMAGE)?;

    let mut sitemap: Vec<(String, &str)> = Vec::new();
    let mut emit = |p: Page| -> Result<()> {
        let rel = if p.path.is_empty() { "index.html".to_string() } else { format!("{}index.html", p.path) };
        write(out, &rel, render(site, &assets, &p).as_bytes())?;
        if p.index {
            sitemap.push((format!("{}{}", site.url, p.path), "daily"));
        }
        Ok(())
    };

    // 첫 화면: 최근 12개월 상위 기여자
    let mut ranked: Vec<&PageContributor> = people.iter().filter(|c| c.c12 > 0).collect();
    ranked.sort_by(|a, b| b.c12.cmp(&a.c12));
    let rows: String = ranked.iter().take(TOP_ON_HOME).enumerate().map(|(i, c)| contributor_row(i + 1, c, repos, c.c12)).collect();
    emit(Page {
        path: "",
        title: "Open Source Contributor Ranking · OSS Rank".into(),
        desc: format!(
            "Ranking of {} developers by contributions accepted into {} open source repositories such as Kafka, Kubernetes, Spring and OpenJDK. Filter by country and field.",
            num(people.len() as u32),
            repos.len()
        ),
        body: format!(
            r#"<div class="hero"><h1>Open source contributors, last 12 months</h1><p>Only contributions accepted by maintainers in <a href="repos/">{} repositories</a> count.</p></div><div class="card flush">{rows}</div>"#,
            repos.len()
        ),
        json_ld: Some(format!(
            r#"{{"@context":"https://schema.org","@type":"WebSite","name":"OSS Rank","url":"{}","description":"Open source contributor ranking based on accepted contributions"}}"#,
            site.url
        )),
        index: true,
    })?;

    // 레포 목록
    let list: String = repos
        .iter()
        .map(|r| {
            format!(
                r#"<a class="row" href="r/{n}/"><span class="who"><b>{n}</b><span>{f}</span></span></a>"#,
                n = esc(r.name),
                f = esc(&[r.field_names.join(", "), r.lang.unwrap_or("").to_string()].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" · "))
            )
        })
        .collect();
    emit(Page {
        path: "repos/",
        title: "Tracked repositories · OSS Rank".into(),
        desc: format!("The {} open source repositories whose accepted contributions are counted, grouped by field.", repos.len()),
        body: format!(r#"<div class="hero"><h1>We track {} repositories</h1></div><div class="card flush">{list}</div>"#, repos.len()),
        json_ld: None,
        index: true,
    })?;

    // 등록 안내, 위젯 만들기 (내용은 앱이 그린다)
    emit(Page {
        path: "join/",
        title: "Get a repository listed · OSS Rank".into(),
        desc: "How to request a repository, the listing criteria, and how to link your commit email or opt out.".into(),
        body: r#"<div class="hero"><h1>Getting a repo listed and managing your record</h1></div>"#.into(),
        json_ld: None,
        index: true,
    })?;
    emit(Page {
        path: "widget/",
        title: "README widget · OSS Rank".into(),
        desc: "Add your open source contribution rank to your GitHub profile README. Pick the repositories, their order, theme and language.".into(),
        body: r#"<div class="hero"><h1>README widget</h1></div>"#.into(),
        json_ld: None,
        index: true,
    })?;

    // 레포별 기여자 랭킹
    for (ri, r) in repos.iter().enumerate() {
        let mut top: Vec<&(usize, u32)> = repo_people[ri].iter().collect();
        top.sort_by(|a, b| b.1.cmp(&a.1));
        let rows: String = top.iter().take(TOP_ON_REPO).enumerate().map(|(i, (pi, n))| contributor_row(i + 1, &people[*pi], repos, *n)).collect();
        let path = format!("r/{}/", r.name);
        emit(Page {
            path: &path,
            title: format!("{} contributors · OSS Rank", r.name),
            desc: format!(
                "Top contributors to {} by accepted contributions in the last 12 months. {}",
                r.name,
                r.desc.unwrap_or("")
            ),
            body: format!(
                r#"<div class="hero"><h1>{n}</h1><p>{d}</p></div><div class="card flush">{rows}</div>"#,
                n = esc(r.name),
                d = esc(r.desc.unwrap_or(""))
            ),
            json_ld: None,
            index: !top.is_empty(),
        })?;
    }

    // 기여자 프로필
    let mut pages = 0;
    for c in people.iter().filter(|c| c.has_page()) {
        let login = c.login.unwrap_or_default();
        let mut rs: Vec<&(usize, u32, u32)> = c.repos.iter().collect();
        rs.sort_by(|a, b| b.2.cmp(&a.2));
        let repo_list: String = rs
            .iter()
            .map(|(ri, a, b)| {
                format!(
                    r#"<a class="item" href="r/{n}/"><b>{n}</b><span>{a} in the last 12 months · {b} total</span></a>"#,
                    n = esc(repos[*ri].name),
                    a = num(*a),
                    b = num(*b)
                )
            })
            .collect();
        let recent: String = c
            .items
            .iter()
            .take(RECENT_ON_PROFILE)
            .map(|(d, ri, title, url)| {
                format!(r#"<a class="item" href="{}"><b>{}</b><span>{} · {}</span></a>"#, esc(url), esc(title), esc(d), esc(repos[*ri].name))
            })
            .collect();
        let top_names: Vec<&str> = rs.iter().take(3).map(|r| repos[r.0].name).collect();
        let where_ = c.country_name.as_deref().map(|n| format!(" from {n}")).unwrap_or_default();
        let rank = c.rank_global.map(|r| format!(" Ranked #{} in the last 12 months.", num(r as u32))).unwrap_or_default();
        let path = format!("u/{}/", c.key);
        emit(Page {
            path: &path,
            title: format!("{} (@{login}) · Open source contributions · OSS Rank", c.name),
            desc: format!(
                "{}{where_} has {} accepted open source contributions to {} repositories including {}.{rank}",
                c.name,
                num(c.call),
                c.repos.len(),
                top_names.join(", ")
            ),
            body: format!(
                r#"<div class="card"><div class="phead">{av}<div><h2>{name}</h2><p><a href="https://github.com/{login}">@{login}</a></p></div></div>
<div class="stats"><div class="stat"><span>Last 12 months</span><b>{c12}</b></div><div class="stat"><span>All time</span><b>{call}</b></div><div class="stat"><span>Repositories</span><b>{nr}</b></div></div></div>
<div class="card flush"><h2>By repository</h2>{repo_list}</div><div class="card flush"><h2>Recent contributions</h2>{recent}</div>"#,
                av = avatar_html(c),
                name = esc(c.name),
                login = esc(login),
                c12 = num(c.c12),
                call = num(c.call),
                nr = c.repos.len()
            ),
            json_ld: Some(format!(
                r#"{{"@context":"https://schema.org","@type":"ProfilePage","mainEntity":{{"@type":"Person","name":"{}","alternateName":"{}","identifier":"{}","sameAs":["https://github.com/{}"]}}}}"#,
                json_str(c.name),
                json_str(login),
                json_str(login),
                json_str(login)
            )),
            index: true,
        })?;
        pages += 1;
    }

    // 미리 만들지 않은 주소(이메일 기여자 등)는 404.html이 같은 앱을 띄워 그린다
    let fallback = render(
        site,
        &assets,
        &Page {
            path: "",
            title: "OSS Rank".into(),
            desc: String::new(),
            body: r#"<div class="hero"><h1>…</h1></div>"#.into(),
            json_ld: None,
            index: false,
        },
    );
    write(out, "404.html", fallback.as_bytes())?;

    let mut xml = String::from(r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
"#);
    for (loc, freq) in &sitemap {
        let _ = writeln!(xml, "<url><loc>{}</loc><lastmod>{}</lastmod><changefreq>{freq}</changefreq></url>", esc(loc), site.generated);
    }
    xml.push_str("</urlset>\n");
    write(out, "sitemap.xml", xml.as_bytes())?;
    write(out, "robots.txt", format!("User-agent: *\nAllow: /\nSitemap: {}sitemap.xml\n", site.url).as_bytes())?;
    Ok(pages)
}

fn json_str(s: &str) -> String {
    serde_json::to_string(s).map(|q| q[1..q.len() - 1].to_string()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_format() {
        assert_eq!(num(0), "0");
        assert_eq!(num(999), "999");
        assert_eq!(num(1000), "1,000");
        assert_eq!(num(1234567), "1,234,567");
    }

    #[test]
    fn escapes_html() {
        assert_eq!(esc(r#"<a href="x">&'"#), "&lt;a href=&quot;x&quot;&gt;&amp;&#39;");
    }
}
