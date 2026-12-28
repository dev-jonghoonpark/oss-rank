// GitHub 프로필 README 위젯(SVG)을 그린다.
// Vercel 함수(api/card.js, api/badge.js)와 사이트의 "위젯 만들기" 미리 보기가 같은 이 파일을 쓴다.
// 이미지는 GitHub가 프록시로 가져가므로 웹 폰트를 쓸 수 없어 시스템 글꼴만 쓴다.
//
// 데이터(사이트의 data/w/<아이디>.json):
//   { l, n, c, cn: { en, ko } | null, rg, rc, c12, call, repos: [[이름, 12개월, 전체], ...], up }

export const MAX_REPOS = 3;

const FONT = "-apple-system, BlinkMacSystemFont, 'Segoe UI', 'Apple SD Gothic Neo', 'Malgun Gothic', 'Noto Sans KR', Helvetica, Arial, sans-serif";

const PALETTE = {
  light: { bg: '#ffffff', border: '#e5e8eb', fg: '#191f28', sub: '#6b7684', accent: '#3182f6', track: '#f2f4f6' },
  dark: { bg: '#0d1117', border: '#30363d', fg: '#e6edf3', sub: '#8b949e', accent: '#4b91f7', track: '#21262d' },
};

const LABELS = {
  en: {
    brand: 'OSS Rank', rank: 'Global rank', inCountry: c => `Rank in ${c}`, last12: 'Last 12 months', allTime: 'All time',
    repos: 'Repositories', top: 'Top repositories', picked: 'Repositories', updated: 'Updated', unranked: 'Unranked',
    contributions: n => `${num(n)} contributions`, notFound: 'Not ranked yet',
  },
  ko: {
    brand: '오픈소스 랭킹', rank: '전체 순위', inCountry: c => `${c} 순위`, last12: '최근 12개월', allTime: '전체 기간',
    repos: '기여한 레포', top: '주요 레포', picked: '레포', updated: '갱신', unranked: '순위 없음',
    contributions: n => `기여 ${num(n)}건`, notFound: '아직 랭킹에 없어요',
  },
};

export const num = n => String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ',');
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const truncate = (s, max) => (s.length <= max ? s : s.slice(0, max - 1) + '…');

// 대략적인 글자 너비 (시스템 글꼴, px). 배지 너비를 정하는 데만 쓴다.
function textWidth(s, size) {
  let w = 0;
  for (const c of s) {
    if (/[0-9a-z]/.test(c)) w += 0.56;
    else if (/[A-Z]/.test(c)) w += 0.66;
    else if (' ·,.'.includes(c)) w += 0.3;
    else if (c === '#') w += 0.6;
    else if (c.charCodeAt(0) < 128) w += 0.5;
    else w += 1.0; // 한글 등
  }
  return w * size;
}

/** URL의 옵션을 정리한다. 이상한 값은 기본값으로. 기간 기본값은 카드가 전체 기간, 배지가 최근 12개월. */
export function parseOptions(params, kind = 'card') {
  const get = k => (params.get(k) || '').trim();
  const theme = get('theme') === 'dark' ? 'dark' : 'light';
  const lang = get('lang') === 'ko' ? 'ko' : 'en';
  const p = get('period');
  const period = p === '12m' || p === 'all' ? p : kind === 'badge' ? '12m' : 'all';
  const repos = [...new Set(get('repos').split(',').map(s => s.trim().toLowerCase()).filter(Boolean))].slice(0, MAX_REPOS);
  const nRaw = parseInt(get('n'), 10);
  const n = Number.isFinite(nRaw) ? Math.max(0, Math.min(MAX_REPOS, nRaw)) : (repos.length || MAX_REPOS);
  return { theme, lang, period, repos, n };
}

/**
 * 카드에 보여 줄 레포를 고른다.
 * - repos를 주면 그 순서대로 (전체 이름이나 owner를 뺀 이름 모두 됨), 기여가 없는 레포는 건너뛴다.
 * - 안 주면 기간(period) 기준 기여가 많은 순으로 n개.
 */
export function pickRepos(d, { repos, n, period }) {
  const col = period === '12m' ? 1 : 2;
  const mine = d.repos.filter(r => r[col] > 0);
  let picked;
  if (repos.length) {
    picked = repos.map(q => mine.find(r => r[0].toLowerCase() === q) || mine.find(r => r[0].split('/')[1].toLowerCase() === q)).filter(Boolean);
    picked = [...new Map(picked.map(r => [r[0], r])).values()];
  } else {
    picked = [...mine].sort((a, b) => b[col] - a[col]);
  }
  return picked.slice(0, n).map(r => ({ name: r[0], count: r[col] }));
}

export function card(d, opts) {
  const p = PALETTE[opts.theme] || PALETTE.light;
  const l = LABELS[opts.lang] || LABELS.en;
  const rows = pickRepos(d, opts);
  const withRepos = rows.length > 0;
  const w = withRepos ? 495 : 290, h = 205;
  const rank = r => (r ? `#${num(r)}` : l.unranked);
  const country = d.cn ? d.cn[opts.lang] || d.cn.en : null;

  const stats = [[l.last12, num(d.c12)], [l.allTime, num(d.call)], [l.repos, num(d.repos.length)]]
    .map(([k, v], i) => `<text x="${25 + i * 88}" y="142" class="k">${esc(k)}</text><text x="${25 + i * 88}" y="165" class="v">${esc(v)}</text>`).join('');
  const countryRank = country && d.rc
    ? `<text x="150" y="84" class="k">${esc(l.inCountry(country))}</text><text x="150" y="111" class="big2">#${num(d.rc)}</text>` : '';

  let right = '';
  if (withRepos) {
    const max = Math.max(1, ...rows.map(r => r.count));
    right = `<line x1="290" y1="22" x2="290" y2="172" stroke="${p.border}"/>
<text x="310" y="58" class="k">${esc(opts.repos.length ? l.picked : l.top)}${opts.period === '12m' ? ` · ${esc(l.last12)}` : ''}</text>
${rows.map((r, i) => {
    const y = 86 + i * 38, bar = Math.max(4, 160 * (r.count / max));
    const short = r.name.split('/')[1] || r.name;
    return `<text x="310" y="${y}" class="r">${esc(truncate(short, 17))}</text><rect x="310" y="${y + 7}" width="160" height="5" rx="2.5" fill="${p.track}"/><rect x="310" y="${y + 7}" width="${bar.toFixed(1)}" height="5" rx="2.5" fill="${p.accent}"/><text x="470" y="${y}" class="n" text-anchor="end">${num(r.count)}</text>`;
  }).join('')}`;
  }
  const title = `${d.n} — ${l.brand}`;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" role="img" aria-label="${esc(title)}">
<title>${esc(title)}</title>
<style>
text { font-family: ${FONT}; fill: ${p.fg}; }
.name { font-size: 17px; font-weight: 700; } .brand { font-size: 11px; font-weight: 700; fill: ${p.accent}; }
.k { font-size: 11.5px; fill: ${p.sub}; } .v { font-size: 18px; font-weight: 700; }
.big { font-size: 26px; font-weight: 800; fill: ${p.accent}; } .big2 { font-size: 20px; font-weight: 800; }
.r { font-size: 12px; font-weight: 600; } .n { font-size: 12px; fill: ${p.sub}; } .foot { font-size: 10px; fill: ${p.sub}; }
</style>
<rect x="0.5" y="0.5" width="${w - 1}" height="${h - 1}" rx="14" fill="${p.bg}" stroke="${p.border}"/>
<rect x="25" y="18" width="14" height="14" rx="4" fill="${p.accent}"/><text x="32" y="29" text-anchor="middle" style="font-size:9px;font-weight:800;fill:#fff">O</text>
<text x="45" y="29" class="brand">${esc(l.brand)}</text>
<text x="25" y="58" class="name">${esc(truncate(d.n, withRepos ? 26 : 22))}</text>
<text x="25" y="84" class="k">${esc(l.rank)}</text><text x="25" y="112" class="big">${esc(rank(d.rg))}</text>
${countryRank}
${stats}
${right}
<text x="25" y="190" class="foot">@${esc(d.l)} · ${esc(l.updated)} ${esc(d.up)}</text>
</svg>
`;
}

/** shields.io 모양의 한 줄 배지. 밝은·어두운 배경 모두에서 읽히는 색이라 테마가 따로 없다. */
export function badge(d, opts) {
  const l = LABELS[opts.lang] || LABELS.en;
  const count = opts.period === 'all' ? d.call : d.c12;
  const left = l.brand;
  const right = d.rg && opts.period !== 'all' ? `#${num(d.rg)} · ${l.contributions(count)}` : l.contributions(count);
  return shield(left, right);
}

export function notFound(lang, kind) {
  const l = LABELS[lang] || LABELS.en;
  if (kind === 'badge') return shield(l.brand, l.notFound, '#8b95a1');
  const p = PALETTE.light;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="290" height="80" viewBox="0 0 290 80" role="img" aria-label="${esc(l.notFound)}">
<rect x="0.5" y="0.5" width="289" height="79" rx="14" fill="${p.bg}" stroke="${p.border}"/>
<text x="25" y="34" style="font-family:${FONT};font-size:11px;font-weight:700;fill:${p.accent}">${esc(l.brand)}</text>
<text x="25" y="56" style="font-family:${FONT};font-size:14px;fill:${p.sub}">${esc(l.notFound)}</text>
</svg>
`;
}

function shield(left, right, color = '#3182f6') {
  const size = 11;
  const lw = Math.round(textWidth(left, size) + 20), rw = Math.round(textWidth(right, size) + 20), w = lw + rw;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="20" viewBox="0 0 ${w} 20" role="img" aria-label="${esc(`${left}: ${right}`)}">
<title>${esc(`${left}: ${right}`)}</title>
<linearGradient id="s" x2="0" y2="100%"><stop offset="0" stop-color="#bbb" stop-opacity=".1"/><stop offset="1" stop-opacity=".1"/></linearGradient>
<clipPath id="r"><rect width="${w}" height="20" rx="3" fill="#fff"/></clipPath>
<g clip-path="url(#r)"><rect width="${lw}" height="20" fill="#555"/><rect x="${lw}" width="${rw}" height="20" fill="${color}"/><rect width="${w}" height="20" fill="url(#s)"/></g>
<g fill="#fff" text-anchor="middle" font-family="${FONT}" font-size="11">
<text x="${lw / 2}" y="15" fill="#010101" fill-opacity=".3">${esc(left)}</text><text x="${lw / 2}" y="14">${esc(left)}</text>
<text x="${lw + rw / 2}" y="15" fill="#010101" fill-opacity=".3">${esc(right)}</text><text x="${lw + rw / 2}" y="14">${esc(right)}</text>
</g>
</svg>
`;
}
