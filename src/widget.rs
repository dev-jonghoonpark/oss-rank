//! GitHub 프로필 README에 넣는 위젯(SVG).
//!
//! 정적 사이트라서 요청마다 그릴 수 없으므로, 빌드할 때 사람마다 정해진 조합을 미리 만들어 둔다.
//!   u/<아이디>/card-<light|dark>-<en|ko>.svg   카드 (이름, 순위, 기여 수, 주요 레포)
//!   u/<아이디>/badge-<en|ko>.svg               한 줄 배지
//! GitHub 테마를 따라가게 하려면 README에서 <picture>로 light·dark 두 장을 고른다 (위젯 만들기 페이지가 코드를 만들어 준다).
//! 이미지는 GitHub가 프록시로 가져가므로 웹 폰트를 쓸 수 없어 시스템 글꼴만 쓴다.

use crate::pages::esc;

pub const THEMES: &[&str] = &["light", "dark"];
pub const LANGS: &[&str] = &["en", "ko"];

pub struct WidgetData<'a> {
    pub name: &'a str,
    pub login: &'a str,
    pub country_name_en: Option<&'a str>,
    pub country_name_ko: Option<&'a str>,
    pub c12: u32,
    pub call: u32,
    pub repos: usize,
    pub rank_global: Option<usize>,
    pub rank_country: Option<usize>,
    /// (레포 이름, 전체 기여) 상위 몇 개
    pub top: Vec<(&'a str, u32)>,
    pub updated: &'a str,
}

struct Palette {
    bg: &'static str,
    border: &'static str,
    fg: &'static str,
    sub: &'static str,
    accent: &'static str,
    track: &'static str,
}

fn palette(theme: &str) -> Palette {
    if theme == "dark" {
        Palette { bg: "#0d1117", border: "#30363d", fg: "#e6edf3", sub: "#8b949e", accent: "#4b91f7", track: "#21262d" }
    } else {
        Palette { bg: "#ffffff", border: "#e5e8eb", fg: "#191f28", sub: "#6b7684", accent: "#3182f6", track: "#f2f4f6" }
    }
}

struct Labels {
    brand: &'static str,
    rank: &'static str,
    in_country: fn(&str) -> String,
    last12: &'static str,
    all_time: &'static str,
    repos: &'static str,
    top: &'static str,
    updated: &'static str,
    unranked: &'static str,
    contributions: fn(u32) -> String,
}

fn labels(lang: &str) -> Labels {
    if lang == "ko" {
        Labels {
            brand: "오픈소스 랭킹",
            rank: "전체 순위",
            in_country: |c| format!("{c} 순위"),
            last12: "최근 12개월",
            all_time: "전체 기간",
            repos: "기여한 레포",
            top: "주요 레포",
            updated: "갱신",
            unranked: "순위 없음",
            contributions: |n| format!("기여 {}건", num(n)),
        }
    } else {
        Labels {
            brand: "OSS Rank",
            rank: "Global rank",
            in_country: |c| format!("Rank in {c}"),
            last12: "Last 12 months",
            all_time: "All time",
            repos: "Repositories",
            top: "Top repositories",
            updated: "Updated",
            unranked: "Unranked",
            contributions: |n| format!("{} contributions", num(n)),
        }
    }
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

/// 대략적인 글자 너비 (시스템 글꼴, px). 배지 너비를 정하는 데만 쓴다.
fn text_width(s: &str, size: f32) -> f32 {
    s.chars()
        .map(|c| {
            if c.is_ascii_digit() || c.is_ascii_lowercase() { 0.56 }
            else if c.is_ascii_uppercase() { 0.66 }
            else if c == ' ' || c == '·' || c == ',' || c == '.' { 0.3 }
            else if c == '#' { 0.6 }
            else if c.is_ascii() { 0.5 }
            else { 1.0 } // 한글 등
        })
        .sum::<f32>()
        * size
}

const FONT: &str = "-apple-system, BlinkMacSystemFont, 'Segoe UI', 'Apple SD Gothic Neo', 'Malgun Gothic', 'Noto Sans KR', Helvetica, Arial, sans-serif";

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max { s.to_string() } else { format!("{}…", s.chars().take(max - 1).collect::<String>()) }
}

pub fn card(d: &WidgetData, theme: &str, lang: &str) -> String {
    let p = palette(theme);
    let l = labels(lang);
    let country = if lang == "ko" { d.country_name_ko } else { d.country_name_en };
    let rank = |r: Option<usize>| r.map(|r| format!("#{}", num(r as u32))).unwrap_or_else(|| l.unranked.to_string());
    let (w, h) = (495, 205);

    let mut stats = String::new();
    let cells = [(l.last12, num(d.c12)), (l.all_time, num(d.call)), (l.repos, num(d.repos as u32))];
    for (i, (k, v)) in cells.iter().enumerate() {
        let x = 25 + i * 88;
        stats += &format!(
            r#"<text x="{x}" y="142" class="k">{}</text><text x="{x}" y="165" class="v">{}</text>"#,
            esc(k),
            esc(v)
        );
    }
    let mut top = String::new();
    let max = d.top.iter().map(|t| t.1).max().unwrap_or(1).max(1);
    for (i, (name, n)) in d.top.iter().take(3).enumerate() {
        let y = 86 + i as u32 * 38;
        let bar = (160.0 * (*n as f32 / max as f32)).max(4.0);
        // 소유자는 빼고 레포 이름만 (spring-projects/spring-boot → spring-boot). 숫자와 겹치지 않게 자른다.
        let short = name.split('/').nth(1).unwrap_or(name);
        top += &format!(
            r#"<text x="310" y="{y}" class="r">{}</text><rect x="310" y="{by}" width="160" height="5" rx="2.5" fill="{track}"/><rect x="310" y="{by}" width="{bar:.1}" height="5" rx="2.5" fill="{accent}"/><text x="470" y="{y}" class="n" text-anchor="end">{}</text>"#,
            esc(&truncate(short, 17)),
            num(*n),
            by = y + 7,
            track = p.track,
            accent = p.accent
        );
    }
    let country_rank = match (country, d.rank_country) {
        (Some(c), Some(r)) => format!(
            r#"<text x="150" y="84" class="k">{}</text><text x="150" y="111" class="big2">#{}</text>"#,
            esc(&(l.in_country)(c)),
            num(r as u32)
        ),
        _ => String::new(),
    };
    let title = format!("{} — {}", d.name, l.brand);
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" aria-label="{aria}">
<title>{aria}</title>
<style>
text {{ font-family: {FONT}; fill: {fg}; }}
.name {{ font-size: 17px; font-weight: 700; }}
.brand {{ font-size: 11px; font-weight: 700; fill: {accent}; }}
.k {{ font-size: 11.5px; fill: {sub}; }}
.v {{ font-size: 18px; font-weight: 700; }}
.big {{ font-size: 26px; font-weight: 800; fill: {accent}; }}
.big2 {{ font-size: 20px; font-weight: 800; }}
.r {{ font-size: 12px; font-weight: 600; }}
.n {{ font-size: 12px; fill: {sub}; }}
.foot {{ font-size: 10px; fill: {sub}; }}
</style>
<rect x="0.5" y="0.5" width="{w1}" height="{h1}" rx="14" fill="{bg}" stroke="{border}"/>
<rect x="25" y="18" width="14" height="14" rx="4" fill="{accent}"/><text x="32" y="29" text-anchor="middle" style="font-size:9px;font-weight:800;fill:#fff">O</text>
<text x="45" y="29" class="brand">{brand}</text>
<text x="25" y="58" class="name">{name}</text>
<text x="25" y="84" class="k">{rank_label}</text><text x="25" y="112" class="big">{rank_g}</text>
{country_rank}
{stats}
<line x1="290" y1="22" x2="290" y2="172" stroke="{border}"/>
<text x="310" y="58" class="k">{top_label}</text>
{top}
<text x="25" y="190" class="foot">@{login} · {updated_label} {updated}</text>
</svg>
"#,
        w1 = w - 1,
        h1 = h - 1,
        aria = esc(&title),
        fg = p.fg,
        sub = p.sub,
        accent = p.accent,
        bg = p.bg,
        border = p.border,
        brand = esc(l.brand),
        name = esc(&truncate(d.name, 26)),
        rank_label = esc(l.rank),
        rank_g = esc(&rank(d.rank_global)),
        top_label = esc(l.top),
        login = esc(d.login),
        updated_label = esc(l.updated),
        updated = esc(d.updated),
    )
}

/// shields.io 모양의 한 줄 배지. 밝은·어두운 배경 모두에서 읽히는 색이라 테마가 따로 없다.
pub fn badge(d: &WidgetData, lang: &str) -> String {
    let l = labels(lang);
    let left = l.brand.to_string();
    let right = match d.rank_global {
        Some(r) => format!("#{} · {}", num(r as u32), (l.contributions)(d.c12)),
        None => (l.contributions)(d.call),
    };
    let size = 11.0;
    let lw = (text_width(&left, size) + 20.0).round();
    let rw = (text_width(&right, size) + 20.0).round();
    let w = lw + rw;
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="20" viewBox="0 0 {w} 20" role="img" aria-label="{aria}">
<title>{aria}</title>
<linearGradient id="s" x2="0" y2="100%"><stop offset="0" stop-color="#bbb" stop-opacity=".1"/><stop offset="1" stop-opacity=".1"/></linearGradient>
<clipPath id="r"><rect width="{w}" height="20" rx="3" fill="#fff"/></clipPath>
<g clip-path="url(#r)"><rect width="{lw}" height="20" fill="#555"/><rect x="{lw}" width="{rw}" height="20" fill="#3182f6"/><rect width="{w}" height="20" fill="url(#s)"/></g>
<g fill="#fff" text-anchor="middle" font-family="{FONT}" font-size="11">
<text x="{lx}" y="15" fill="#010101" fill-opacity=".3">{left}</text><text x="{lx}" y="14">{left}</text>
<text x="{rx}" y="15" fill="#010101" fill-opacity=".3">{right}</text><text x="{rx}" y="14">{right}</text>
</g>
</svg>
"##,
        aria = esc(&format!("{}: {right}", l.brand)),
        lx = lw / 2.0,
        rx = lw + rw / 2.0,
        left = esc(&left),
        right = esc(&right),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> WidgetData<'static> {
        WidgetData {
            name: "Jane <Doe>",
            login: "jane",
            country_name_en: Some("South Korea"),
            country_name_ko: Some("한국"),
            c12: 1234,
            call: 5678,
            repos: 3,
            rank_global: Some(42),
            rank_country: Some(1),
            top: vec![("apache/kafka", 50), ("openjdk/jdk", 20)],
            updated: "2026-12-28",
        }
    }

    #[test]
    fn card_escapes_and_has_numbers() {
        for theme in THEMES {
            for lang in LANGS {
                let svg = card(&sample(), theme, lang);
                assert!(svg.contains("Jane &lt;Doe&gt;"));
                assert!(!svg.contains("Jane <Doe>"));
                assert!(svg.contains("#42") && svg.contains("1,234"));
            }
        }
    }

    #[test]
    fn badge_widths_grow_with_text() {
        let a = badge(&sample(), "en");
        let mut d = sample();
        d.c12 = 1;
        let b = badge(&d, "en");
        let width = |s: &str| s.split("width=\"").nth(1).unwrap().split('"').next().unwrap().parse::<f32>().unwrap();
        assert!(width(&a) > width(&b));
    }
}
