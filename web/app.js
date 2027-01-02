// ───────────────────────── 다국어 ─────────────────────────
// 화면 문구는 모두 여기 있다. 언어를 추가하려면 LANGS에 한 줄, I18N에 같은 키를 가진 사전을 하나 더한다.
// 사전에 없는 키는 en → ko 순서로 대신 보여 준다. 분야·생태계·국가 이름도 같은 언어 코드를 쓴다.
const LANGS = [{ code: 'ko', label: '한국어', locale: 'ko-KR' }, { code: 'en', label: 'English', locale: 'en-US' }];
const I18N = {
  ko: {
    w_hero: 'GitHub 프로필에<br>내 순위를 달아 보세요', w_sub: '카드나 배지를 고르고, 만들어진 코드를 프로필 README에 붙여 넣으면 돼요. 매일 자동으로 갱신돼요.',
    w_user: 'GitHub 아이디', w_user_ph: '아이디나 이름으로 찾기', w_type: '모양', w_card: '카드', w_badge: '배지',
    w_theme: '테마', w_auto: '자동', w_light: '밝게', w_dark: '어둡게', w_lang: '언어',
    w_preview: '미리 보기', w_code: 'README에 붙여 넣을 코드', w_copy: '코드 복사', w_copied: '복사했어요',
    w_pick: '아이디를 입력하면 미리 보기가 나와요.', w_not_found: '그 아이디는 랭킹에 없어요.',
    w_not_eligible: v => `위젯은 GitHub 계정과 연결되고 기여가 ${v.n}건 이상인 사람에게 만들어져요.`,
    w_auto_note: '자동: 보는 사람이 GitHub를 다크 모드로 쓰면 어두운 카드가 보여요.',
    w_period: '기간', w_repos: '보여 줄 레포', w_repos_desc: '카드 오른쪽에 보일 레포를 정해요. 직접 고르면 고른 순서대로 보여요.',
    w_mode_auto: '기여 많은 순', w_mode_pick: '직접 고르기', w_count: '레포 개수', w_auto_desc: v => v.n ? `기여가 많은 레포 ${v.n}개를 보여 줘요.` : '레포 없이 순위와 기여 수만 보여 줘요.',
    w_order: '보여 줄 순서 (위가 먼저)', w_pick_hint: '아래 목록에서 레포를 최대 3개까지 골라 주세요.', w_my_repos: v => `내가 기여한 레포 ${v.n}개`,
    w_up: '위로', w_down: '아래로', w_no_server: '위젯 서버(Vercel)를 연결하는 중이에요. 연결되면 여기에 붙여 넣을 코드가 나와요.',
    w_cta: 'README 위젯 만들기', w_cta_desc: 'GitHub 프로필에 이 순위를 카드나 배지로 달 수 있어요.', w_link: 'README 위젯',
    brand: '오픈소스 랭킹', tab_rank: '랭킹', tab_repos: '레포', tab_join: '등록 안내', tab_widget: 'README 위젯', title_rank: '오픈소스 기여자 랭킹',
    p12: '최근 12개월', pall: '전체 기간',
    hero_rank: v => `${v.when} ${v.where ? v.where + ' ' : ''}오픈소스 기여자<br><em>${v.n}명</em>의 순위예요`,
    when12: '최근 12개월', whenall: v => `${v.year}년부터`,
    hero_sub: v => `${v.repos}에서 메인테이너가 받아들인 기여만 셉니다 · ${v.date} 갱신`,
    hero_repos: v => `레포 <b>${v.n}개</b>`, hero_repos_f: v => `레포 ${v.total}개 중 <b>${v.n}개</b>`,
    view_all: v => `전체 ${v.n}건 보기`, all_title: v => `${v.name}의 기여`, all_sub: v => `${v.n}건 · ${v.page}/${v.pages} 페이지`, all_sub_capped: v => `${v.n}건 중 최근 ${v.shown}건 · ${v.page}/${v.pages} 페이지`,
    prev: '이전', next: '다음', to_profile: '‹ 프로필',
    f_country: '국가', f_country_ph: '전체 · 국가 검색', all_countries: '전체 국가',
    chip_country: '국가', chip_field: '분야', chip_repo: '레포', chip_attr: '생태계·언어', all: '전체', more_n: v => `${v.x} 외 ${v.n}`,
    reset: '초기화', partial: '일부 선택', close: '닫기', whole: v => `${v.x} 전체`, level1: '분야', level2: '세부 분야', show_n: v => `${v.n}명 보기`,
    sheet_country: '국가', sheet_field: '분야', sheet_repo: '레포', sheet_attr: '생태계 · 주 언어',
    sheet_ph_country: '국가 이름으로 찾기', sheet_ph_field: '분야·세부 분야 찾기', sheet_ph_repo: '레포 이름·설명으로 찾기', sheet_ph_attr: '생태계·언어 찾기',
    repo_scope: v => `${v.x} 안의 레포 ${v.n}개`, repo_more: v => `${v.n}개가 더 있어요. 검색해서 찾아 주세요.`, name_search_short: '이름·아이디 검색',
    share: '링크 복사', share_done: '복사했어요', share_title: '지금 필터가 걸린 랭킹 링크를 복사해요', share_prompt: '이 링크를 복사하세요',
    f_top: '분야', f_top_ph: '전체 · 분야 검색', f_sub: '세부 분야', f_sub_ph: '전체 · 세부 분야 검색',
    f_sub_in: v => `${v.x} 안에서 검색`, f_repo: '레포', f_repo_ph: '전체 · 레포 이름으로 검색',
    f_attr: '생태계 · 주 언어', f_attr_ph: '전체 · 검색해서 추가',
    all_fields: '전체 분야', select_all: v => `${v.x} 전체`, back_to: v => `‹ ${v.x}`, clear_all: '전체 해제',
    add_more: '더 추가하기', change: '바꾸려면 검색', none_found: '찾는 항목이 없어요', remove: v => `${v.x} 빼기`,
    g_field: '분야', g_eco: '생태계', g_lang: '주 언어', g_repo: '레포',
    people: v => `${v.n}명`, repos_n: v => `레포 ${v.n}개`, unit: '건',
    name_search: '이름이나 GitHub 아이디로 찾기', empty: '조건에 맞는 기여자가 없어요', more: v => `${v.n}명 더 보기`,
    back: '‹ 랭킹', not_found: '기여자를 찾을 수 없어요', profile_fail: '프로필을 불러오지 못했어요', data_fail: '데이터를 불러오지 못했어요',
    unlinked: 'GitHub 계정 미연동', latest_commit: '최신 커밋 보기',
    stat12: '최근 12개월', statall: '전체 기간', statrepos: '기여한 레포',
    by_repo: '레포별 기여', recent: '최근 기여', maintainer: '메인테이너',
    repo_line: v => `${v.field} · 최근 12개월 ${v.a}건 · 전체 ${v.b}건`,
    link_title: '본인이라면 GitHub 계정과 연동해 보세요',
    link_desc: '커밋에 쓴 이메일을 GitHub 설정의 Emails에 추가하고 인증하면, 일주일 안에 계정과 합쳐져요.', link_cta: '연동 방법 보기',
    repos_hero: v => `집계하는 레포는<br><em>${v.n}개</em>예요`,
    repos_sub: '큰 분야와 세부 분야로 묶었어요. 두 분야에 걸친 레포는 양쪽에 다 나와요.',
    repos_search: '레포 이름·설명·언어로 찾기', repos_none: '찾는 레포가 없어요', repos_found: v => `${v.n}개 찾음`,
    repos_missing: '빠진 레포가 있나요?', repos_request: '등록 요청하기',
    mode_pr: '머지된 PR 기준', mode_commit: '커밋 기준', contributors: '기여자', show_all: v => `${v.n}개 모두 보기`,
    join_hero: '레포 등록과<br>내 기록 관리 방법', join_sub: '모든 요청은 GitHub 이슈로 받아요. 운영자가 확인한 뒤 반영합니다.',
    j_req: '레포 등록 요청', j_req_desc: '집계에 넣고 싶은 오픈소스 레포가 있다면 알려 주세요.',
    j_s1: '등록 기준을 확인해요', j_s1d: '아래 기준을 모두 충족하는 레포만 등록할 수 있어요.',
    j_s2: '이슈 양식을 작성해요', j_s2d: '레포 이름(owner/name), 분야, 추천 이유를 적어 주세요.',
    j_s3: '운영자가 검토해요', j_s3d: '기준을 확인하고 분야를 정한 뒤 목록에 추가해요.',
    j_s4: '다음 갱신 때 반영돼요', j_s4d: '매일 새벽 3시쯤 갱신하고, 그 레포의 지난 기여까지 함께 집계해요.',
    j_req_cta: '레포 등록 요청하기',
    j_crit: '등록 기준', j_crit_desc: '메인테이너가 리뷰하고 받아들인 기여를 셀 수 있는 레포여야 해요.',
    j_c1: 'OSI 승인 라이선스를 쓰는 레포', j_c2: '최근 6개월 안에 반영된 기여가 있는 레포',
    j_c3: '최근 12개월 동안 서로 다른 외부 기여자가 20명 이상인 레포',
    j_c4: 'GitHub PR이나 메일링 리스트에서 공개 리뷰를 거쳐 반영하는 레포', j_c5: '학습용·예제·awesome-list·번역 전용이 아닌 레포',
    j_link: '커밋이 내 계정으로 안 잡힐 때', j_link_desc: '커밋 기준 레포(Linux, Spring 등)는 커밋 이메일로 사람을 구분해요.',
    j_l1: 'GitHub 설정의 Emails로 가요', j_l1d: '커밋에 쓴 이메일(회사 메일, @openjdk.org 등)을 추가해요.',
    j_l2: '인증 메일을 확인해요', j_l2d: '이메일은 비공개로 둬도 괜찮아요.',
    j_l3: '기다리면 끝이에요', j_l3d: '일주일 안에 그 이메일의 지난 기여까지 모두 내 계정으로 합쳐져요.',
    j_link_cta: 'GitHub 이메일 설정 열기',
    j_user: '국가 지정 · 랭킹에서 빠지기', j_user_desc: '국가는 GitHub 프로필의 위치(location)로 판단해요. 위치를 적어 두면 따로 요청하지 않아도 돼요.',
    j_u1: '위치를 공개하기 싫다면 국가만 따로 지정할 수 있어요.', j_u2: '랭킹에 나오고 싶지 않다면 언제든 빠질 수 있어요.',
    j_u3: '요청한 GitHub 계정 본인 것만 처리해요.', j_user_cta: '국가 지정 · 제외 요청하기',
    foot1: 'PR 기준 레포는 기본 브랜치에 머지된 PR을, 커밋 기준 레포는 기본 브랜치의 커밋을 셉니다. 봇과 본인 개인 레포에 한 기여는 빼요. 메인테이너가 자기 PR을 직접 머지한 것도 기여로 셉니다.',
    foot2: v => `전체 기간은 ${v.since} 이후`, source: '소스 코드',
  },
  en: {
    w_hero: 'Put your rank<br>on your GitHub profile', w_sub: 'Pick a card or a badge and paste the code into your profile README. It updates every day.',
    w_user: 'GitHub username', w_user_ph: 'Search by username or name', w_type: 'Style', w_card: 'Card', w_badge: 'Badge',
    w_theme: 'Theme', w_auto: 'Auto', w_light: 'Light', w_dark: 'Dark', w_lang: 'Language',
    w_preview: 'Preview', w_code: 'Code for your README', w_copy: 'Copy code', w_copied: 'Copied',
    w_pick: 'Enter a username to see a preview.', w_not_found: "That username isn't in the ranking.",
    w_not_eligible: v => `Widgets are made for people linked to a GitHub account with at least ${v.n} contributions.`,
    w_auto_note: 'Auto: viewers who use GitHub in dark mode see the dark card.',
    w_period: 'Period', w_repos: 'Repositories to show', w_repos_desc: 'Choose the repositories on the right side of the card. Picked ones appear in the order you set.',
    w_mode_auto: 'Most contributions', w_mode_pick: 'Pick myself', w_count: 'Number of repositories', w_auto_desc: v => v.n ? `Shows your top ${v.n} repositories by contributions.` : 'Shows only your rank and contribution counts.',
    w_order: 'Display order (top first)', w_pick_hint: 'Pick up to 3 repositories from the list below.', w_my_repos: v => `Repositories you contributed to (${v.n})`,
    w_up: 'Move up', w_down: 'Move down', w_no_server: 'The widget server (Vercel) is being connected. The code to paste will appear here once it is ready.',
    w_cta: 'Make a README widget', w_cta_desc: 'Show this rank on your GitHub profile as a card or a badge.', w_link: 'README widget',
    brand: 'OSS Rank', tab_rank: 'Ranking', tab_repos: 'Repos', tab_join: 'Get listed', tab_widget: 'README widget', title_rank: 'Open Source Contributor Ranking',
    p12: 'Last 12 months', pall: 'All time',
    hero_rank: v => `Open source contributors${v.where ? ' in ' + v.where : ''}, ${v.when}<br><em>${v.n}</em> ranked`,
    when12: 'last 12 months', whenall: v => `since ${v.year}`,
    hero_sub: v => `Counting only contributions accepted by maintainers in ${v.repos} · Updated ${v.date}`,
    hero_repos: v => `<b>${v.n}</b> repositories`, hero_repos_f: v => `<b>${v.n}</b> of ${v.total} repositories`,
    view_all: v => `View all ${v.n}`, all_title: v => `Contributions by ${v.name}`, all_sub: v => `${v.n} total · page ${v.page} of ${v.pages}`, all_sub_capped: v => `Latest ${v.shown} of ${v.n} · page ${v.page} of ${v.pages}`,
    prev: 'Previous', next: 'Next', to_profile: '‹ Profile',
    f_country: 'Country', f_country_ph: 'All · search countries', all_countries: 'All countries',
    chip_country: 'Country', chip_field: 'Field', chip_repo: 'Repository', chip_attr: 'Ecosystem · Language', all: 'All', more_n: v => `${v.x} +${v.n}`,
    reset: 'Reset', partial: 'Partly selected', close: 'Close', whole: v => `All of ${v.x}`, level1: 'Fields', level2: 'Subfields', show_n: v => `Show ${v.n}`,
    sheet_country: 'Country', sheet_field: 'Field', sheet_repo: 'Repository', sheet_attr: 'Ecosystem · Primary language',
    sheet_ph_country: 'Find a country', sheet_ph_field: 'Find a field or subfield', sheet_ph_repo: 'Find by repository name or description', sheet_ph_attr: 'Find an ecosystem or language',
    repo_scope: v => `${v.n} repositories in ${v.x}`, repo_more: v => `${v.n} more. Search to find them.`, name_search_short: 'Search people',
    share: 'Copy link', share_done: 'Copied', share_title: 'Copy a link to this ranking with the current filters', share_prompt: 'Copy this link',
    f_top: 'Field', f_top_ph: 'All · search fields', f_sub: 'Subfield', f_sub_ph: 'All · search subfields',
    f_sub_in: v => `Search within ${v.x}`, f_repo: 'Repository', f_repo_ph: 'All · search by repository name',
    f_attr: 'Ecosystem · Primary language', f_attr_ph: 'All · search to add',
    all_fields: 'All fields', select_all: v => `All of ${v.x}`, back_to: v => `‹ ${v.x}`, clear_all: 'Clear all',
    add_more: 'Add more', change: 'Search to change', none_found: 'No matches', remove: v => `Remove ${v.x}`,
    g_field: 'Fields', g_eco: 'Ecosystems', g_lang: 'Primary languages', g_repo: 'Repositories',
    people: v => `${v.n}`, repos_n: v => `${v.n} repo${v.raw === 1 ? '' : 's'}`, unit: '',
    name_search: 'Search by name or GitHub username', empty: 'No contributors match', more: v => `Show ${v.n} more`,
    back: '‹ Ranking', not_found: 'Contributor not found', profile_fail: "Couldn't load the profile", data_fail: "Couldn't load data",
    unlinked: 'Not linked to a GitHub account', latest_commit: 'View latest commit',
    stat12: 'Last 12 months', statall: 'All time', statrepos: 'Repositories',
    by_repo: 'By repository', recent: 'Recent contributions', maintainer: 'Maintainer',
    repo_line: v => `${v.field} · ${v.a} in the last 12 months · ${v.b} total`,
    link_title: 'Is this you? Link it to your GitHub account',
    link_desc: 'Add the email you used in your commits under Emails in your GitHub settings and verify it. Your contributions will be merged within a week.',
    link_cta: 'How to link',
    repos_hero: v => `We track<br><em>${v.n}</em> repositories`,
    repos_sub: 'Grouped by field and subfield. Repositories that span two fields appear in both.',
    repos_search: 'Search by name, description or language', repos_none: 'No repositories match', repos_found: v => `${v.n} found`,
    repos_missing: 'Missing a repository?', repos_request: 'Request it',
    mode_pr: 'counts merged PRs', mode_commit: 'counts commits', contributors: 'contributors', show_all: v => `Show all ${v.n}`,
    join_hero: 'Getting a repo listed<br>and managing your record', join_sub: 'All requests go through GitHub issues. A maintainer reviews each one.',
    j_req: 'Request a repository', j_req_desc: "Tell us about an open source repository you'd like us to track.",
    j_s1: 'Check the criteria', j_s1d: 'Only repositories that meet all the criteria below can be listed.',
    j_s2: 'Fill in the issue form', j_s2d: 'Give the repository (owner/name), its field, and why it should be listed.',
    j_s3: 'A maintainer reviews it', j_s3d: 'We check the criteria, assign a field, and add it to the list.',
    j_s4: 'It shows up in the next update', j_s4d: 'We update daily around 3 AM KST and include its past contributions.',
    j_req_cta: 'Request a repository',
    j_crit: 'Criteria', j_crit_desc: 'We need to be able to count contributions that maintainers reviewed and accepted.',
    j_c1: 'Uses an OSI-approved license', j_c2: 'Has accepted contributions in the last 6 months',
    j_c3: 'Had at least 20 distinct outside contributors in the last 12 months',
    j_c4: 'Accepts changes through public review (GitHub PRs or a mailing list)', j_c5: 'Is not a tutorial, sample, awesome-list or translation-only repository',
    j_link: "When your commits aren't linked to you", j_link_desc: 'For commit-based repositories (Linux, Spring, etc.) we identify people by commit email.',
    j_l1: 'Open Emails in your GitHub settings', j_l1d: 'Add the email you used in your commits (work email, @openjdk.org, etc.).',
    j_l2: 'Verify it', j_l2d: 'The email can stay private.',
    j_l3: "That's it", j_l3d: 'Within a week, all past contributions from that email are merged into your account.',
    j_link_cta: 'Open GitHub email settings',
    j_user: 'Set your country · Opt out', j_user_desc: 'We infer your country from the location on your GitHub profile. If it is set, you do not need to do anything.',
    j_u1: "If you'd rather not show a location, you can set just the country.", j_u2: "If you don't want to appear in the ranking, you can opt out at any time.",
    j_u3: 'We only process requests for the GitHub account that opens the issue.', j_user_cta: 'Request country setting or opt-out',
    foot1: 'For PR-based repositories we count PRs merged into the default branch; for commit-based ones, commits on the default branch. Bots and contributions to your own personal repositories are excluded. Maintainers merging their own PRs count too.',
    foot2: v => `"All time" starts at ${v.since}`, source: 'Source code',
  },
};
// 국가 이름: 코드 → { 언어 코드: 이름 }
// 국가 이름은 web/countries.txt에서 빌드가 ranking.json에 넣어 준다 (정적 페이지·위젯과 같은 목록)
let COUNTRIES = {};

const load = (k, d) => { try { return localStorage.getItem(k) ?? d; } catch { return d; } };
const save = (k, v) => { try { localStorage.setItem(k, v); } catch {} };
let lang = load('lang', (navigator.language || '').toLowerCase().startsWith('ko') ? 'ko' : 'en');
if (!LANGS.some(l => l.code === lang)) lang = 'ko';
const locale = () => LANGS.find(l => l.code === lang).locale;
// 키를 현재 언어 → en → ko 순서로 찾는다. 값이 함수면 변수를 넣어 부른다.
function t(key, vars = {}) {
  const v = I18N[lang]?.[key] ?? I18N.en[key] ?? I18N.ko[key] ?? key;
  return typeof v === 'function' ? v(vars) : v;
}
// { ko: ..., en: ... } 꼴의 값을 현재 언어로 고른다.
const loc = obj => obj?.[lang] ?? obj?.en ?? obj?.ko ?? '';
const allNames = obj => Object.values(obj || {}).join(' ').toLowerCase();
const num = n => n.toLocaleString(locale());
const countryName = c => loc(COUNTRIES[c]) || c;
const flag = c => /^[A-Z]{2}$/.test(c) ? String.fromCodePoint(...[...c].map(ch => 0x1F1E6 + ch.charCodeAt(0) - 65)) : '🌐';

// ───────────────────────── 상태 ─────────────────────────
const PAGE = 50;
// picks: 'f:분야' 'e:생태계' 'l:언어' 'r:레포'. 같은 종류끼리는 OR, 종류 사이는 AND.
const state = { period: '12m', country: 'ALL', picks: new Set(), q: '', shown: PAGE };
let DATA = null, FIELD = {}, ECO = {};
const $view = document.getElementById('view');
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const repoUrl = p => `https://github.com/${DATA.source_repo}${p}`;
const short = name => name.split('/')[1];
// 'data' → 큰 분야 이름, 'data/stream' → '큰 분야 › 세부 분야' (short면 세부 분야 이름만)
const fieldName = (k, short) => {
  if (!k.includes('/')) return loc(FIELD[k]?.name) || k;
  const sub = loc(FIELD[k]?.name) || k;
  return short ? sub : `${loc(FIELD[k.split('/')[0]]?.name)} › ${sub}`;
};

// 분야(1단계)를 고르면 그 분야 전체, 그 안의 세부 분야(2단계)도 고르면 그 분야는 고른 세부 분야로 좁혀진다.
function inFieldScope(repo, by) {
  const tops = by.f.filter(f => !f.includes('/')), subs = by.f.filter(f => f.includes('/'));
  if (!tops.length && !subs.length) return true;
  return repo.fields.some(f => {
    if (subs.includes(f)) return true;
    const top = f.split('/')[0];
    return tops.includes(top) && !subs.some(sf => sf.startsWith(top + '/'));
  });
}
const picksBy = () => {
  const by = { f: [], e: [], l: [], r: [] };
  for (const p of state.picks) by[p[0]].push(p.slice(2));
  return by;
};

function repoIncluded(repo) {
  if (!state.picks.size) return true;
  const by = { f: [], e: [], l: [], r: [] };
  for (const p of state.picks) by[p[0]].push(p.slice(2));
  return inFieldScope(repo, by) && (!by.r.length || by.r.includes(repo.name))
      && (!by.e.length || by.e.includes(repo.eco)) && (!by.l.length || by.l.includes(repo.lang));
}

function scored() {
  const pi = state.period === '12m' ? 1 : 2;
  const q = state.q.trim().toLowerCase();
  const out = [];
  for (const c of DATA.contributors) {
    if (state.country !== 'ALL' && c.c !== state.country) continue;
    if (q && !(c.n || '').toLowerCase().includes(q) && !(c.l || '').toLowerCase().includes(q)) continue;
    let total = 0; const repos = [];
    for (const r of c.r) {
      const repo = DATA.repos[r[0]];
      if (!repoIncluded(repo)) continue;
      if (r[pi] > 0) { total += r[pi]; repos.push([repo.name, r[pi]]); }
    }
    if (total > 0) out.push({ c, total, repos: repos.sort((a, b) => b[1] - a[1]) });
  }
  out.sort((a, b) => b.total - a.total || b.repos.length - a.repos.length);
  return out;
}

function avatar(c) {
  if (c.a) return `<img class="av" src="${esc(c.a)}" alt="" loading="lazy">`;
  return `<span class="av">${esc((c.n || '?').trim().charAt(0).toUpperCase())}</span>`;
}

// ───────────────────────── 필터 ─────────────────────────
// 필터 바(칩)를 누르면 선택 패널이 열린다. 데스크톱은 가운데 창, 휴대폰은 아래에서 올라오는 시트.
// 바꾼 내용은 바로 랭킹에 반영되고, 패널 아래 버튼에 결과 인원이 보인다.

function counts() {
  const field = {}, eco = {}, lang = {};
  for (const r of DATA.repos) {
    for (const f of new Set([...r.fields, ...r.fields.map(f => f.split('/')[0])])) field[f] = (field[f] || 0) + 1;
    eco[r.eco] = (eco[r.eco] || 0) + 1;
    if (r.lang) lang[r.lang] = (lang[r.lang] || 0) + 1;
  }
  return { field, eco, lang };
}
const repoN = n => t('repos_n', { n: num(n), raw: n });
const words = f => `${allNames(f.name)} ${allNames(f.desc)} ${(f.kw || []).join(' ').toLowerCase()} ${f.key}`;

function pickBadge(v) {
  const k = v.slice(2), kind = v[0];
  if (kind === 'f') return { v, kind: k.includes('/') ? 's' : 'f', label: fieldName(k, true), title: fieldName(k) };
  if (kind === 'r') return { v, kind, label: short(k), title: k };
  if (kind === 'e') return { v, kind, label: loc(ECO[k]?.name) || k };
  return { v, kind, label: k };
}

// 분야 선택 규칙: 한 분야는 "전체"이거나 "고른 세부 분야들"이다.
function toggleTop(top) {
  const v = 'f:' + top, had = state.picks.has(v);
  [...state.picks].filter(x => x.startsWith(v + '/')).forEach(x => state.picks.delete(x));
  had ? state.picks.delete(v) : state.picks.add(v);
}
function toggleSub(key) {
  const top = key.split('/')[0], tv = 'f:' + top, sv = 'f:' + key;
  const subs = DATA.fields.find(f => f.key === top).subs.map(sf => 'f:' + sf.key);
  if (state.picks.has(tv)) {            // 분야 전체에서 하나를 빼면 나머지 세부 분야가 남는다
    state.picks.delete(tv); subs.filter(s => s !== sv).forEach(s => state.picks.add(s));
  } else {
    state.picks.has(sv) ? state.picks.delete(sv) : state.picks.add(sv);
  }
  if (subs.every(s => state.picks.has(s))) { subs.forEach(s => state.picks.delete(s)); state.picks.add(tv); } // 다 고르면 분야 전체로
}
const topState = top => state.picks.has('f:' + top) ? 'all'
  : [...state.picks].some(v => v.startsWith(`f:${top}/`)) ? 'some' : 'none';

// 분야 범위가 바뀌면 그 밖으로 나간 레포 선택은 뺀다
function pruneRepos() {
  const by = picksBy(), byName = Object.fromEntries(DATA.repos.map(r => [r.name, r]));
  for (const v of [...state.picks].filter(v => v.startsWith('r:'))) {
    const r = byName[v.slice(2)];
    if (r && !inFieldScope(r, { ...by, r: [] })) state.picks.delete(v);
  }
}

// 칩에 보여 줄 요약: "전체" / "데이터" / "데이터 외 2"
function summary(list) {
  if (!list.length) return t('all');
  return list.length === 1 ? list[0] : t('more_n', { x: list[0], n: list.length - 1 });
}
function chipValues() {
  const by = picksBy();
  return {
    country: state.country === 'ALL' ? [] : [`${flag(state.country)} ${countryName(state.country)}`],
    field: by.f.map(k => fieldName(k, true)),
    repo: by.r.map(short),
    attr: [...by.e.map(k => loc(ECO[k]?.name) || k), ...by.l],
  };
}
const SHEETS = ['country', 'field', 'repo', 'attr'];
const chevron = '<svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true"><path d="M3 4.5l3 3 3-3" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg>';

function drawFilterBar() {
  const vals = chipValues();
  document.getElementById('chips').innerHTML = SHEETS.map(k => `
    <button type="button" class="fchip ${vals[k].length ? 'on' : ''}" data-sheet="${k}" aria-haspopup="dialog">
      <span>${t('chip_' + k)}</span><b>${esc(summary(vals[k]))}</b>${chevron}</button>`).join('');
  const badges = [
    ...(state.country === 'ALL' ? [] : [{ v: 'country', kind: 'c', label: vals.country[0] }]),
    ...[...state.picks].map(pickBadge),
  ];
  const act = document.getElementById('active');
  act.hidden = !badges.length;
  act.innerHTML = badges.map(b => `<span class="badge" data-k="${b.kind}" title="${esc(b.title || b.label)}">${esc(b.label)}<button type="button" data-rm="${esc(b.v)}" aria-label="${esc(t('remove', { x: b.label }))}">✕</button></span>`).join('')
    + `<button type="button" class="reset" id="reset-all">${t('reset')}</button>`;
}

// ── 선택 패널 ──
const sheet = { kind: null, q: '', focus: null, mobileSub: false };

function openSheet(kind) {
  sheet.kind = kind; sheet.q = '';
  const tops = picksBy().f.map(k => k.split('/')[0]);
  sheet.focus = kind === 'field' ? (tops[0] || DATA.fields[0].key) : null;
  sheet.mobileSub = false;
  const root = document.getElementById('sheet-root');
  root.innerHTML = `<div class="sheet-backdrop"></div>
    <div class="sheet" role="dialog" aria-modal="true" aria-labelledby="sheet-title">
      <div class="sheet-head"><h3 id="sheet-title">${t('sheet_' + kind)}</h3>
        <button type="button" class="sheet-x" aria-label="${t('close')}">✕</button></div>
      ${kind === 'country' || kind === 'repo' || kind === 'field' || kind === 'attr' ? `<label class="search sheet-search">
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.5-3.5"/></svg>
        <input id="sq" type="search" autocomplete="off" placeholder="${esc(t('sheet_ph_' + kind))}"></label>` : ''}
      <div class="sheet-body" id="sheet-body"></div>
      <div class="sheet-foot"><button type="button" class="ghost" id="sheet-reset">${t('reset')}</button>
        <button type="button" class="primary" id="sheet-done"></button></div>
    </div>`;
  document.body.style.overflow = 'hidden';
  const sq = document.getElementById('sq');
  sq.oninput = () => { sheet.q = sq.value.trim().toLowerCase(); drawSheet(); };
  if (matchMedia('(hover: hover)').matches) sq.focus();
  root.querySelector('.sheet-backdrop').onclick = closeSheet;
  root.querySelector('.sheet-x').onclick = closeSheet;
  document.getElementById('sheet-done').onclick = closeSheet;
  document.getElementById('sheet-reset').onclick = () => { resetKind(kind); applied(); };
  document.getElementById('sheet-body').onclick = onSheetClick;
  drawSheet();
}
function closeSheet() {
  if (sheet.kind) track('filter_apply', { filter: sheet.kind, selected: [...state.picks].length + (state.country === 'ALL' ? 0 : 1) });
  sheet.kind = null;
  document.getElementById('sheet-root').innerHTML = '';
  document.body.style.overflow = '';
  document.querySelector(`.fchip[data-sheet]`)?.blur();
}
function resetKind(kind) {
  if (kind === 'country') { state.country = 'ALL'; return; }
  const test = { field: v => v[0] === 'f', repo: v => v[0] === 'r', attr: v => v[0] === 'e' || v[0] === 'l' }[kind];
  [...state.picks].filter(test).forEach(v => state.picks.delete(v));
}
// 선택이 바뀔 때마다: 범위 밖 레포 정리 → 랭킹·필터 바·패널 다시 그림
function applied() {
  pruneRepos(); state.shown = PAGE;
  refreshRank(); drawFilterBar(); syncUrl();
  if (sheet.kind) drawSheet();
}

// ── 랭킹 필터 ↔ 주소. 주소만 있으면 누구나 같은 필터가 걸린 랭킹을 본다 ──
//   ?period=all&country=KR&field=data,db/olap&repo=apache/kafka&eco=asf&lang=Rust&q=kim
const URL_KEYS = { field: 'f', repo: 'r', eco: 'e', lang: 'l' };
function readFilters(params) {
  state.period = params.get('period') === 'all' ? 'all' : '12m';
  const c = (params.get('country') || '').trim().toUpperCase();
  state.country = c && (COUNTRIES[c] || DATA.contributors.some(x => x.c === c)) ? c : 'ALL';
  state.q = params.get('q') || '';
  state.picks = new Set();
  const repoNames = new Set(DATA.repos.map(r => r.name)), langs = new Set(DATA.repos.map(r => r.lang).filter(Boolean));
  const valid = { f: k => !!FIELD[k], r: k => repoNames.has(k), e: k => !!ECO[k], l: k => langs.has(k) };
  for (const [key, p] of Object.entries(URL_KEYS)) {
    for (const v of (params.get(key) || '').split(',').map(x => x.trim()).filter(Boolean)) if (valid[p](v)) state.picks.add(`${p}:${v}`);
  }
  pruneRepos();
  state.shown = PAGE;
}
function filterQuery() {
  const q = new URLSearchParams();
  if (state.period !== '12m') q.set('period', state.period);
  if (state.country !== 'ALL') q.set('country', state.country);
  for (const [key, p] of Object.entries(URL_KEYS)) {
    const list = [...state.picks].filter(v => v[0] === p).map(v => v.slice(2));
    if (list.length) q.set(key, list.join(','));
  }
  if (state.q.trim()) q.set('q', state.q.trim());
  // 사람이 읽기 쉽게 / 와 , 는 그대로 둔다
  return q.toString().replace(/%2F/gi, '/').replace(/%2C/gi, ',');
}
// 필터를 바꿀 때마다 주소를 바꾼다 (뒤로 가기 기록은 쌓지 않는다)
function syncUrl() {
  const qs = filterQuery();
  const url = new URL(qs ? `./?${qs}` : './', document.baseURI);
  if (url.href !== location.href) history.replaceState(null, '', url);
}

const check = on => `<span class="ck ${on === true ? 'on' : on === 'some' ? 'some' : ''}" aria-hidden="true"></span>`;
const srow = (attrs, on, label, sub, right, extra = '') =>
  `<button type="button" class="srow" ${attrs} role="${on === null ? 'button' : 'checkbox'}" aria-checked="${on === true}">
    ${on === null ? '' : check(on)}<span class="sl"><b>${label}</b>${sub ? `<small>${sub}</small>` : ''}</span>
    ${right ? `<span class="sr">${right}</span>` : ''}${extra}</button>`;

function drawSheet() {
  const body = document.getElementById('sheet-body');
  const q = sheet.q, c = counts();
  let html = '';
  if (sheet.kind === 'country') {
    const n = {};
    for (const ct of DATA.contributors) n[ct.c] = (n[ct.c] || 0) + 1;
    const rows = [['ALL', `🌏 ${t('all_countries')}`, '', DATA.contributors.length],
      ...Object.entries(n).sort((a, b) => (a[0] === 'UNKNOWN') - (b[0] === 'UNKNOWN') || b[1] - a[1])
        .map(([code, k]) => [code, `${flag(code)} ${countryName(code)}`, code === 'UNKNOWN' ? '' : (lang === 'en' ? COUNTRIES[code]?.ko : COUNTRIES[code]?.en) || '', k])]
      .filter(([code]) => !q || (code !== 'ALL' && `${allNames(COUNTRIES[code])} ${code}`.toLowerCase().includes(q)));
    html = rows.map(([code, label, sub, k]) => srow(`data-country="${code}"`, state.country === code, esc(label), esc(sub), t('people', { n: num(k) }))).join('');
  } else if (sheet.kind === 'field') {
    if (q) {
      // 검색: 분야·세부 분야를 함께 찾아 경로와 보여 준다
      html = DATA.fields.filter(f => c.field[f.key]).flatMap(f => [
        words(f).includes(q) ? srow(`data-top="${f.key}"`, topState(f.key) === 'all' ? true : topState(f.key) === 'some' ? 'some' : false, esc(loc(f.name)), esc(loc(f.desc)), repoN(c.field[f.key])) : '',
        ...f.subs.filter(sf => c.field[sf.key] && `${words(sf)} ${allNames(f.name)}`.includes(q)).map(sf =>
          srow(`data-sub="${sf.key}"`, state.picks.has('f:' + f.key) || state.picks.has('f:' + sf.key), esc(loc(sf.name)), esc(`${loc(f.name)} · ${loc(sf.desc)}`), repoN(c.field[sf.key]))),
      ]).join('');
    } else {
      // 두 칸: 왼쪽 분야(1단계), 오른쪽 고른 분야의 세부 분야(2단계)
      const focus = DATA.fields.find(f => f.key === sheet.focus) || DATA.fields[0];
      const left = DATA.fields.filter(f => c.field[f.key]).map(f => {
        const st = topState(f.key);
        return `<button type="button" class="prow ${f.key === focus.key ? 'focus' : ''}" data-focus="${f.key}">
          <span class="sl"><b>${esc(loc(f.name))}</b><small>${repoN(c.field[f.key])}</small></span>
          ${st !== 'none' ? `<span class="dot ${st}" aria-label="${st === 'all' ? t('all') : t('partial')}"></span>` : ''}<span class="chev">›</span></button>`;
      }).join('');
      const all = state.picks.has('f:' + focus.key);
      const right = srow(`data-top="${focus.key}"`, all ? true : topState(focus.key) === 'some' ? 'some' : false,
          esc(t('whole', { x: loc(focus.name) })), esc(loc(focus.desc)), repoN(c.field[focus.key]))
        + focus.subs.filter(sf => c.field[sf.key]).map(sf =>
          srow(`data-sub="${sf.key}"`, all || state.picks.has('f:' + sf.key), esc(loc(sf.name)), esc(loc(sf.desc)), repoN(c.field[sf.key]))).join('');
      html = `<div class="panes ${sheet.mobileSub ? 'show-sub' : ''}">
        <div class="pane pane-top"><div class="pane-title">${t('level1')}</div>${left}</div>
        <div class="pane pane-sub"><div class="pane-title"><button type="button" class="pane-back" data-back="1">‹ ${t('level1')}</button><span>${esc(loc(focus.name))} · ${t('level2')}</span></div>${right}</div>
      </div>`;
    }
  } else if (sheet.kind === 'repo') {
    const by = picksBy(), people = {};
    for (const ct of DATA.contributors) for (const r of ct.r) people[r[0]] = (people[r[0]] || 0) + 1;
    const scoped = DATA.repos.map((r, i) => [r, i]).filter(([r]) => inFieldScope(r, { ...by, r: [] }));
    const rank = r => { const n = r.name.toLowerCase(); return !q ? 0 : n === q || n.endsWith('/' + q) ? 0 : n.includes(q) ? 1 : 2; };
    const rows = scoped.filter(([r]) => !q || `${r.name} ${r.desc || ''} ${r.lang || ''}`.toLowerCase().includes(q))
      .sort((a, b) => rank(a[0]) - rank(b[0]) || (people[b[1]] || 0) - (people[a[1]] || 0));
    const scopeNote = by.f.length ? `<p class="sheet-note">${t('repo_scope', { n: num(scoped.length), x: esc(summary(by.f.map(k => fieldName(k, true)))) })}</p>` : '';
    html = scopeNote + rows.slice(0, 100).map(([r, i]) => srow(`data-repo="${esc(r.name)}"`, state.picks.has('r:' + r.name), esc(r.name),
      esc([fieldName(r.fields[0]), r.lang].filter(Boolean).join(' · ')), t('people', { n: num(people[i] || 0) }))).join('')
      + (rows.length > 100 ? `<p class="sheet-note">${t('repo_more', { n: num(rows.length - 100) })}</p>` : '');
  } else if (sheet.kind === 'attr') {
    const ecos = DATA.ecosystems.filter(e => c.eco[e.key] && (!q || `${allNames(e.name)} ${e.key}`.includes(q)));
    const langs = Object.entries(c.lang).sort((a, b) => b[1] - a[1]).filter(([l]) => !q || l.toLowerCase().includes(q));
    html = (ecos.length ? `<div class="pane-title">${t('g_eco')}</div>` + ecos.map(e => srow(`data-pick="e:${e.key}"`, state.picks.has('e:' + e.key), esc(loc(e.name)), '', repoN(c.eco[e.key]))).join('') : '')
      + (langs.length ? `<div class="pane-title">${t('g_lang')}</div>` + langs.map(([l, n]) => srow(`data-pick="l:${esc(l)}"`, state.picks.has('l:' + l), esc(l), '', repoN(n))).join('') : '');
  }
  body.innerHTML = html || `<div class="empty">${t('none_found')}</div>`;
  document.getElementById('sheet-done').textContent = t('show_n', { n: num(scored().length) });
}

function onSheetClick(e) {
  const el = e.target.closest('button'); if (!el) return;
  const d = el.dataset;
  if (d.focus) { sheet.focus = d.focus; sheet.mobileSub = true; drawSheet(); return; }
  if (d.back) { sheet.mobileSub = false; drawSheet(); return; }
  if (d.country) state.country = d.country;
  else if (d.top) toggleTop(d.top);
  else if (d.sub) toggleSub(d.sub);
  else if (d.repo) { const v = 'r:' + d.repo; state.picks.has(v) ? state.picks.delete(v) : state.picks.add(v); }
  else if (d.pick) { state.picks.has(d.pick) ? state.picks.delete(d.pick) : state.picks.add(d.pick); }
  else return;
  applied();
}

// ───────────────────────── 랭킹 ─────────────────────────
function rankRows(rows) {
  if (!rows.length) return `<div class="empty">${t('empty')}</div>`;
  let html = '', rank = 0, prev = null;
  rows.slice(0, state.shown).forEach((row, i) => {
    if (row.total !== prev) { rank = i + 1; prev = row.total; }
    const top = row.repos.slice(0, 2).map(([n, k]) => `${short(n)} ${num(k)}`).join(' · ');
    const place = state.country === 'ALL' && row.c.c !== 'UNKNOWN' ? `${flag(row.c.c)} ` : '';
    html += `<a class="row" href="u/${encodeURIComponent(row.c.k)}/">
      <span class="rank ${rank <= 3 ? 'r' + rank : ''}">${rank}</span>${avatar(row.c)}
      <span class="who"><b>${esc(row.c.n)}</b><span>${place}${esc(top)}</span></span>
      <span class="score"><b>${num(row.total)}</b><small>${t('unit')}</small><span>${t('repos_n', { n: row.repos.length, raw: row.repos.length })}</span></span></a>`;
  });
  if (rows.length > state.shown) html += `<button class="more" id="more">${t('more', { n: num(rows.length - state.shown) })}</button>`;
  return html;
}

// 필터 바는 한 번만 그리고, 조건이 바뀌면 제목·목록·칩만 다시 그린다.
function refreshRank() {
  const rows = scored();
  const when = state.period === '12m' ? t('when12') : t('whenall', { year: DATA.backfill_since.slice(0, 4) });
  const where = state.country === 'ALL' ? '' : countryName(state.country);
  const matched = DATA.repos.filter(repoIncluded).length;
  const repos = `<a href="repos/">${matched === DATA.repos.length ? t('hero_repos', { n: num(matched) })
                                                                   : t('hero_repos_f', { n: num(matched), total: num(DATA.repos.length) })}</a>`;
  document.getElementById('hero').innerHTML = `<h1>${t('hero_rank', { when, where: esc(where), n: num(rows.length) })}</h1>
    <p>${t('hero_sub', { repos, date: new Date(DATA.generated_at).toLocaleDateString(locale()) })}</p>`;
  document.getElementById('list').innerHTML = rankRows(rows);
  const more = document.getElementById('more');
  if (more) more.onclick = () => { state.shown += PAGE; refreshRank(); };
}

function renderRank() {
  $view.innerHTML = `<div class="hero" id="hero"></div>
    <div class="card fbox">
      <div class="fbar">
        <div class="seg"><button data-v="12m" class="${state.period === '12m' ? 'on' : ''}">${t('p12')}</button><button data-v="all" class="${state.period === 'all' ? 'on' : ''}">${t('pall')}</button></div>
        <label class="search mini"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.5-3.5"/></svg>
          <input id="q" type="search" placeholder="${esc(t('name_search_short'))}" aria-label="${esc(t('name_search'))}" value="${esc(state.q)}"></label>
        <button type="button" class="share" id="share" title="${esc(t('share_title'))}"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7l-1.7 1.7"/><path d="M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7l1.7-1.7"/></svg><span>${t('share')}</span></button>
      </div>
      <div class="chips" id="chips"></div>
      <div class="active" id="active" hidden></div>
    </div>
    <div class="card flush" id="list"></div>${footer()}
    <div id="sheet-root"></div>`;
  $view.querySelector('.seg').onclick = e => {
    const b = e.target.closest('button'); if (!b) return;
    state.period = b.dataset.v;
    $view.querySelectorAll('.seg button').forEach(x => x.classList.toggle('on', x === b));
    applied();
  };
  document.getElementById('chips').onclick = e => { const b = e.target.closest('[data-sheet]'); if (b) openSheet(b.dataset.sheet); };
  document.getElementById('active').onclick = e => {
    if (e.target.closest('#reset-all')) { state.picks.clear(); state.country = 'ALL'; state.q = ''; document.getElementById('q').value = ''; applied(); return; }
    const rm = e.target.closest('[data-rm]'); if (!rm) return;
    const v = rm.dataset.rm;
    if (v === 'country') state.country = 'ALL';
    else if (v.startsWith('f:') && !v.includes('/')) toggleTop(v.slice(2));
    else state.picks.delete(v);
    applied();
  };
  const q = document.getElementById('q');
  q.oninput = () => { state.q = q.value; state.shown = PAGE; refreshRank(); syncUrl(); };
  document.getElementById('share').onclick = async () => {
    const btn = document.getElementById('share'), label = btn.querySelector('span');
    try { await navigator.clipboard.writeText(location.href); } catch { prompt(t('share_prompt'), location.href); }
    label.textContent = t('share_done'); btn.classList.add('done');
    setTimeout(() => { label.textContent = t('share'); btn.classList.remove('done'); }, 1600);
    track('share_link', { filters: filterQuery() || '(none)' });
  };
  drawFilterBar();
  refreshRank();
}

// ───────────────────────── 프로필 ─────────────────────────
async function renderProfile(key) {
  const back = `<a class="back" href="./">${t('back')}</a>`;
  const c = DATA.contributors.find(x => x.k === key);
  if (!c) { $view.innerHTML = `${back}<div class="card empty">${t('not_found')}</div>`; return; }
  $view.innerHTML = `${back}<div class="card flush"><div class="skel"></div></div>`;
  let p;
  try { p = await (await fetch(`data/u/${encodeURIComponent(key)}.json`)).json(); }
  catch { $view.innerHTML = `${back}<div class="card empty">${t('profile_fail')}</div>`; return; }

  const t12 = c.r.reduce((s, r) => s + r[1], 0), tall = c.r.reduce((s, r) => s + r[2], 0);
  const where = c.c === 'UNKNOWN' ? countryName('UNKNOWN') : `${flag(c.c)} ${countryName(c.c)}`;
  const sub = c.l ? `<a href="https://github.com/${esc(c.l)}">@${esc(c.l)}</a> · ${esc(where)}`
                  : `${t('unlinked')} · <a href="${esc(c.u)}">${t('latest_commit')}</a>`;
  const max = Math.max(...c.r.map(r => r[2]));
  const repos = [...c.r].sort((a, b) => b[2] - a[2]).map(r => {
    const repo = DATA.repos[r[0]];
    const tag = c.m.includes(r[0]) ? `<em class="tag">${t('maintainer')}</em>` : '';
    return `<a class="item" href="https://github.com/${esc(repo.name)}">
      <b>${esc(repo.name)}${tag}</b><span>${esc(t('repo_line', { field: fieldName(repo.fields[0], true), a: num(r[1]), b: num(r[2]) }))}</span>
      <div class="bar"><i style="width:${Math.max(4, r[2] / max * 100)}%"></i></div></a>`;
  }).join('');
  const items = p.items.slice(0, RECENT).map(itemRow).join('');
  const viewAll = p.items.length > RECENT
    ? `<a class="more" href="u/${encodeURIComponent(key)}/all/">${t('view_all', { n: num(tall) })}</a>` : '';

  $view.innerHTML = `${back}
    <div class="card">
      <div class="phead">${avatar(c)}<div><h2>${esc(c.n)}</h2><p>${sub}</p></div></div>
      <div class="stats">
        <div class="stat"><span>${t('stat12')}</span><b>${num(t12)}</b></div>
        <div class="stat"><span>${t('statall')}</span><b>${num(tall)}</b></div>
        <div class="stat"><span>${t('statrepos')}</span><b>${num(c.r.length)}</b></div>
      </div>
    </div>
    ${c.l ? '' : `<div class="card"><h2>${t('link_title')}</h2><p class="desc" style="margin:4px 0 0">${t('link_desc')}</p>
      <a class="cta sub" href="join/">${t('link_cta')}</a></div>`}
    ${c.w ? `<div class="card"><h2>${t('w_cta')}</h2><p class="desc" style="margin:4px 0 0">${t('w_cta_desc')}</p>
      <a class="cta sub" href="widget/?u=${encodeURIComponent(c.l)}">${t('w_cta')}</a></div>` : ''}
    <div class="card flush"><h2>${t('by_repo')}</h2>${repos}</div>
    <div class="card flush"><h2>${t('recent')}</h2>${items}${viewAll}</div>`;
}

const RECENT = 10, PER_PAGE = 30;
const itemRow = ([d, ri, title, url]) =>
  `<a class="item" href="${esc(url)}"><b>${esc(title)}</b><span>${esc(d)} · ${esc(DATA.repos[ri].name)}</span></a>`;

// 한 사람의 기여 전체를 페이지로 나눠 보여 준다.
async function renderAll(key, page) {
  const back = `<a class="back" href="u/${encodeURIComponent(key)}/">${t('to_profile')}</a>`;
  const c = DATA.contributors.find(x => x.k === key);
  if (!c) { $view.innerHTML = `${back}<div class="card empty">${t('not_found')}</div>`; return; }
  let p;
  try { p = await (await fetch(`data/u/${encodeURIComponent(key)}.json`)).json(); }
  catch { $view.innerHTML = `${back}<div class="card empty">${t('profile_fail')}</div>`; return; }
  const tall = c.r.reduce((s, r) => s + r[2], 0);
  const pages = Math.max(1, Math.ceil(p.items.length / PER_PAGE));
  page = Math.min(Math.max(1, page), pages);
  const href = n => `u/${encodeURIComponent(key)}/all/?p=${n}`;
  // 페이지 번호: 처음·끝과 현재 주변 두 개씩, 사이는 …
  const nums = [...new Set([1, pages, page - 2, page - 1, page, page + 1, page + 2])].filter(n => n >= 1 && n <= pages).sort((a, b) => a - b);
  let pager = page > 1 ? `<a href="${href(page - 1)}">${t('prev')}</a>` : '';
  nums.forEach((n, i) => {
    if (i && n - nums[i - 1] > 1) pager += '<span>…</span>';
    pager += `<a class="${n === page ? 'on' : ''}" href="${href(n)}">${n}</a>`;
  });
  if (page < pages) pager += `<a href="${href(page + 1)}">${t('next')}</a>`;
  $view.innerHTML = `${back}
    <div class="hero" style="padding-top:8px"><h1>${esc(t('all_title', { name: c.n }))}</h1>
      <p>${tall > p.items.length ? t('all_sub_capped', { n: num(tall), shown: num(p.items.length), page, pages })
                                 : t('all_sub', { n: num(tall), page, pages })}</p></div>
    <div class="card flush">${p.items.slice((page - 1) * PER_PAGE, page * PER_PAGE).map(itemRow).join('')}
      ${pages > 1 ? `<nav class="pager">${pager}</nav>` : ''}</div>`;
}

// ───────────────────────── 레포 목록 (분야별) ─────────────────────────
const openFields = new Set();
let reposQ = '';
// 레포 탭: 큰 분야 카드 → 세부 분야 → 레포. 검색하면 맞는 레포만 남기고 빈 분야는 숨긴다.
function renderRepos() {
  $view.innerHTML = `
    <div class="hero"><h1>${t('repos_hero', { n: num(DATA.repos.length) })}</h1><p>${t('repos_sub')}</p></div>
    <div class="card filters"><label class="search"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.5-3.5"/></svg>
      <input id="rq" type="search" placeholder="${esc(t('repos_search'))}" value="${esc(reposQ)}"></label></div>
    <div id="repo-list"></div>
    <div class="card"><h2>${t('repos_missing')}</h2><a class="cta sub" href="join/">${t('repos_request')}</a></div>
    ${footer()}`;
  const rq = document.getElementById('rq');
  rq.oninput = () => { reposQ = rq.value; refreshRepos(); };
  refreshRepos();
}

function refreshRepos() {
  const people = DATA.repos.map(() => 0);
  for (const c of DATA.contributors) for (const r of c.r) people[r[0]]++;
  const q = reposQ.trim().toLowerCase();
  const text = r => `${r.name} ${r.desc || ''} ${r.lang || ''} ${allNames(ECO[r.eco]?.name)} ${r.fields.map(f => `${allNames(FIELD[f]?.name)} ${allNames(FIELD[f.split('/')[0]]?.name)}`).join(' ')}`.toLowerCase();
  const all = DATA.repos.map((r, i) => ({ ...r, people: people[i] }))
    .filter(r => !q || text(r).includes(q)).sort((a, b) => b.people - a.people);
  const LIMIT = 5;
  // 레포를 누르면 그 레포의 기여자 랭킹으로 간다
  const row = r => `<a class="row" href="r/${esc(r.name)}/">
    <span class="who"><b>${esc(r.name)}</b><span>${esc([r.lang, loc(ECO[r.eco]?.name), t(r.mode === 'pr' ? 'mode_pr' : 'mode_commit')].filter(Boolean).join(' · '))}</span></span>
    <span class="score"><b>${num(r.people)}</b><span>${t('contributors')}</span></span><span class="chev" style="color:var(--fg3)">›</span></a>`;
  const cards = DATA.fields.map(f => {
    const subs = f.subs.map(sf => ({ sf, rows: all.filter(r => r.fields.includes(sf.key)) })).filter(x => x.rows.length);
    if (!subs.length) return '';
    const count = new Set(subs.flatMap(x => x.rows.map(r => r.name))).size;
    return `<div class="fgroup"><div class="card flush">
      <div class="fhead"><h2>${esc(loc(f.name))} <small style="color:var(--fg3);font-weight:600">${num(count)}</small></h2><p>${esc(loc(f.desc))}</p></div>
      ${subs.map(({ sf, rows }) => {
        const shown = q || openFields.has(sf.key) ? rows : rows.slice(0, LIMIT);
        return `<div class="sub-head"><h3>${esc(loc(sf.name))}<small>${num(rows.length)}</small></h3><p>${esc(loc(sf.desc))}</p></div>
          ${shown.map(row).join('')}
          ${rows.length > shown.length ? `<button class="more small" data-open="${esc(sf.key)}">${t('show_all', { n: num(rows.length) })}</button>` : ''}`;
      }).join('')}
    </div></div>`;
  }).join('');
  const el = document.getElementById('repo-list');
  el.innerHTML = q && !all.length ? `<div class="card empty">${t('repos_none')}</div>`
    : (q ? `<p class="foot" style="padding:0 4px 8px">${t('repos_found', { n: num(all.length) })}</p>` : '') + cards;
  el.querySelectorAll('[data-open]').forEach(b => b.onclick = () => { openFields.add(b.dataset.open); refreshRepos(); });
}

// ───────────────────────── README 위젯 만들기 ─────────────────────────
// 위젯은 Vercel 함수가 주소의 옵션대로 그린다 (vercel/). 미리 보기는 같은 렌더러를 브라우저에서 불러와 그린다.
const widgetState = { u: '', type: 'card', theme: 'auto', lang: '', period: 'all', mode: 'auto', n: 3, picked: [] };
let widgetData = null, widgetRender = null;

function renderWidget() {
  const q = new URLSearchParams(location.search).get('u');
  if (q && q.toLowerCase() !== widgetState.u.toLowerCase()) { widgetState.u = q; widgetState.picked = []; }
  if (!widgetState.lang) widgetState.lang = lang === 'ko' ? 'ko' : 'en';
  const seg = (name, opts) => `<div class="seg" data-w="${name}">` +
    opts.map(([v, l]) => `<button type="button" data-v="${v}" class="${String(widgetState[name]) === String(v) ? 'on' : ''}">${l}</button>`).join('') + '</div>';
  $view.innerHTML = `
    <div class="hero"><h1>${t('w_hero')}</h1><p>${t('w_sub')}</p></div>
    <div class="card wbox">
      <label class="wlabel" for="wu">${t('w_user')}</label>
      <label class="search"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.5-3.5"/></svg>
        <input id="wu" type="search" autocomplete="off" placeholder="${esc(t('w_user_ph'))}" value="${esc(widgetState.u)}"></label>
      <div id="wsugg" class="wsugg"></div>
      <div class="wopts">
        <div><span class="wlabel">${t('w_type')}</span>${seg('type', [['card', t('w_card')], ['badge', t('w_badge')]])}</div>
        <div data-for="card"><span class="wlabel">${t('w_theme')}</span>${seg('theme', [['auto', t('w_auto')], ['light', t('w_light')], ['dark', t('w_dark')]])}</div>
        <div><span class="wlabel">${t('w_lang')}</span>${seg('lang', [['ko', '한국어'], ['en', 'English']])}</div>
        <div><span class="wlabel">${t('w_period')}</span>${seg('period', [['all', t('pall')], ['12m', t('p12')]])}</div>
      </div>
    </div>
    <div class="card wbox" data-for="card" id="wrepos">
      <h2>${t('w_repos')}</h2><p class="desc" style="margin:0">${t('w_repos_desc')}</p>
      ${seg('mode', [['auto', t('w_mode_auto')], ['pick', t('w_mode_pick')]])}
      <div id="wrepo-body"></div>
    </div>
    <div class="card"><h2>${t('w_preview')}</h2><div id="wprev" class="wprev"></div></div>
    <div class="card" id="wcodebox"><h2>${t('w_code')}</h2><pre class="wcode" id="wcode"></pre>
      <button type="button" class="cta" id="wcopy">${t('w_copy')}</button><p class="desc" id="wnote" style="margin:12px 0 0"></p></div>`;
  const input = document.getElementById('wu');
  input.oninput = () => { widgetState.u = input.value.trim(); widgetState.picked = []; loadWidgetData(); };
  $view.querySelectorAll('.seg[data-w]').forEach(sg => sg.onclick = e => {
    const b = e.target.closest('button'); if (!b) return;
    widgetState[sg.dataset.w] = b.dataset.v;
    sg.querySelectorAll('button').forEach(x => x.classList.toggle('on', x === b));
    drawWidget();
  });
  document.getElementById('wsugg').onclick = e => {
    const b = e.target.closest('[data-u]'); if (!b) return;
    widgetState.u = b.dataset.u; input.value = b.dataset.u; widgetState.picked = []; loadWidgetData();
  };
  document.getElementById('wrepo-body').onclick = onRepoClick;
  document.getElementById('wcopy').onclick = async () => {
    const btn = document.getElementById('wcopy');
    try { await navigator.clipboard.writeText(document.getElementById('wcode').textContent); }
    catch { const r = document.createRange(); r.selectNodeContents(document.getElementById('wcode')); getSelection().removeAllRanges(); getSelection().addRange(r); document.execCommand('copy'); }
    btn.textContent = t('w_copied'); setTimeout(() => btn.textContent = t('w_copy'), 1500);
    track('widget_copy', { type: widgetState.type, theme: widgetState.theme, language: widgetState.lang, mode: widgetState.mode });
  };
  if (!widgetRender) import(new URL(DATA.widget_render, document.baseURI).href).then(m => { widgetRender = m; drawWidget(); });
  loadWidgetData();
}

// 고른 사람의 위젯 데이터(data/w/<아이디>.json)를 받는다
async function loadWidgetData() {
  const u = widgetState.u.toLowerCase();
  const c = u && DATA.contributors.find(x => x.l && x.l.toLowerCase() === u);
  widgetData = null;
  drawWidget();
  if (!c) return;
  try {
    const d = await (await fetch(`data/w/${encodeURIComponent(c.l.toLowerCase())}.json`)).json();
    if (widgetState.u.toLowerCase() === u) { widgetData = d; drawWidget(); }
  } catch { /* 데이터가 없으면 안내만 보인다 */ }
}

function onRepoClick(e) {
  const b = e.target.closest('button'); if (!b) return;
  const p = widgetState.picked, name = b.dataset.repo;
  if (b.dataset.n !== undefined) widgetState.n = +b.dataset.n;
  else if (b.dataset.toggle !== undefined) {
    const i = p.indexOf(name);
    if (i >= 0) p.splice(i, 1); else if (p.length < 3) p.push(name);
  } else if (b.dataset.up !== undefined) { const i = p.indexOf(name); if (i > 0) [p[i - 1], p[i]] = [p[i], p[i - 1]]; }
  else if (b.dataset.down !== undefined) { const i = p.indexOf(name); if (i < p.length - 1) [p[i + 1], p[i]] = [p[i], p[i + 1]]; }
  else if (b.dataset.remove !== undefined) p.splice(p.indexOf(name), 1);
  else return;
  drawWidget();
}

// 위젯 주소에 붙일 옵션 (기본값은 빼서 짧게)
function widgetQuery(theme) {
  const s = widgetState, q = new URLSearchParams({ u: widgetData.l });
  if (s.type === 'card' && theme === 'dark') q.set('theme', 'dark');
  if (s.lang === 'ko') q.set('lang', 'ko');
  const defPeriod = s.type === 'badge' ? '12m' : 'all';
  if (s.period !== defPeriod) q.set('period', s.period);
  if (s.type === 'card') {
    if (s.mode === 'pick' && s.picked.length) q.set('repos', s.picked.join(','));
    else if (s.mode === 'auto' && s.n !== 3) q.set('n', s.n);
    else if (s.mode === 'pick') q.set('n', 0);
  }
  return q.toString().replace(/%2F/g, '/').replace(/%2C/g, ',');
}

function drawRepoPicker() {
  const body = document.getElementById('wrepo-body');
  if (!widgetData) { body.innerHTML = ''; return; }
  const s = widgetState, col = s.period === '12m' ? 1 : 2;
  const mine = widgetData.repos.filter(r => r[col] > 0);
  if (s.mode === 'auto') {
    body.innerHTML = `<span class="wlabel">${t('w_count')}</span><div class="seg">${[0, 1, 2, 3].map(n =>
      `<button type="button" data-n="${n}" class="${s.n === n ? 'on' : ''}">${n}</button>`).join('')}</div>
      <p class="desc" style="margin:8px 0 0">${t('w_auto_desc', { n: s.n })}</p>`;
    return;
  }
  // 직접 고르기: 위는 고른 순서(우선순위), 아래는 내 기여 레포 목록
  s.picked = s.picked.filter(n => mine.some(r => r[0] === n));
  const pickedRows = s.picked.map((name, i) => `<div class="wpick"><span class="wnum">${i + 1}</span><b>${esc(name)}</b>
      <button type="button" class="wico" data-up data-repo="${esc(name)}" ${i === 0 ? 'disabled' : ''} aria-label="${t('w_up')}">↑</button>
      <button type="button" class="wico" data-down data-repo="${esc(name)}" ${i === s.picked.length - 1 ? 'disabled' : ''} aria-label="${t('w_down')}">↓</button>
      <button type="button" class="wico" data-remove data-repo="${esc(name)}" aria-label="${t('remove', { x: name })}">✕</button></div>`).join('');
  const list = mine.map(r => {
    const on = s.picked.includes(r[0]);
    return `<button type="button" class="srow" data-toggle data-repo="${esc(r[0])}" role="checkbox" aria-checked="${on}" ${!on && s.picked.length >= 3 ? 'disabled' : ''}>
      <span class="ck ${on ? 'on' : ''}"></span><span class="sl"><b>${esc(r[0])}</b><small>${t('repo_line', { field: fieldName(DATA.repos.find(x => x.name === r[0])?.fields[0] || 'other/unclassified', true), a: num(r[1]), b: num(r[2]) })}</small></span></button>`;
  }).join('');
  body.innerHTML = `<span class="wlabel">${t('w_order')}</span>
    ${pickedRows || `<p class="desc" style="margin:0 0 4px">${t('w_pick_hint')}</p>`}
    <span class="wlabel" style="margin-top:12px">${t('w_my_repos', { n: mine.length })}</span><div class="wlist">${list || `<div class="empty">${t('none_found')}</div>`}</div>`;
}

function drawWidget() {
  if (!document.getElementById('wprev')) return;
  const s = widgetState, u = s.u.toLowerCase();
  const prev = document.getElementById('wprev'), code = document.getElementById('wcode'), box = document.getElementById('wcodebox');
  $view.querySelectorAll('[data-for=card]').forEach(el => el.hidden = s.type !== 'card');
  const c = u && DATA.contributors.find(x => x.l && x.l.toLowerCase() === u);
  const matches = u && !c ? DATA.contributors.filter(x => x.w && (x.l.toLowerCase().includes(u) || x.n.toLowerCase().includes(u))).slice(0, 6) : [];
  document.getElementById('wsugg').innerHTML = matches.map(x =>
    `<button type="button" class="wchip" data-u="${esc(x.l)}">${avatar(x)}<span><b>${esc(x.n)}</b><small>@${esc(x.l)}</small></span></button>`).join('');
  drawRepoPicker();
  if (!c || !widgetData || !widgetRender) {
    prev.innerHTML = `<div class="empty">${!u ? t('w_pick') : !c ? (matches.length ? '' : t('w_not_found')) : '…'}</div>`;
    box.hidden = true;
    return;
  }
  // 미리 보기: Vercel 함수와 같은 렌더러로 브라우저에서 그린다
  const img = theme => {
    const params = new URLSearchParams(widgetQuery(theme));
    const opts = widgetRender.parseOptions(params, s.type);
    const svg = s.type === 'badge' ? widgetRender.badge(widgetData, opts) : widgetRender.card(widgetData, opts);
    return `<img alt="OSS Rank" src="data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}">`;
  };
  const themes = s.type === 'badge' ? ['light'] : s.theme === 'auto' ? ['light', 'dark'] : [s.theme];
  prev.innerHTML = themes.map(th => `<div class="wstage ${th === 'dark' ? 'dark' : ''}">${img(th)}</div>`).join('');

  if (!DATA.widget_url) {
    box.hidden = false; code.textContent = t('w_no_server'); document.getElementById('wcopy').hidden = true;
    document.getElementById('wnote').textContent = ''; return;
  }
  document.getElementById('wcopy').hidden = false;
  box.hidden = false;
  const base = DATA.widget_url, profile = new URL(`u/${encodeURIComponent(widgetData.l)}/`, document.baseURI).href;
  const src = th => `${base}/${s.type}.svg?${widgetQuery(th)}`;
  code.textContent = s.type === 'card' && s.theme === 'auto'
    ? `<a href="${profile}">\n  <picture>\n    <source media="(prefers-color-scheme: dark)" srcset="${src('dark')}">\n    <img src="${src('light')}" alt="OSS Rank">\n  </picture>\n</a>`
    : `[![OSS Rank](${src(s.type === 'card' ? s.theme : 'light')})](${profile})`;
  document.getElementById('wnote').textContent = s.type === 'card' && s.theme === 'auto' ? t('w_auto_note') : '';
}

// ───────────────────────── 등록 안내 ─────────────────────────
function renderJoin() {
  const steps = keys => `<ol class="steps">${keys.map(k => `<li><div><b>${t(k)}</b><span>${t(k + 'd')}</span></div></li>`).join('')}</ol>`;
  const checks = keys => `<ul class="checks">${keys.map(k => `<li>${t(k)}</li>`).join('')}</ul>`;
  $view.innerHTML = `
    <div class="hero"><h1>${t('join_hero')}</h1><p>${t('join_sub')}</p></div>
    <div class="card"><h2>${t('j_req')}</h2><p class="desc">${t('j_req_desc')}</p>
      ${steps(['j_s1', 'j_s2', 'j_s3', 'j_s4'])}
      <a class="cta" href="${repoUrl('/issues/new?template=repo-request.yml')}">${t('j_req_cta')}</a></div>
    <div class="card"><h2>${t('j_crit')}</h2><p class="desc">${t('j_crit_desc')}</p>${checks(['j_c1', 'j_c2', 'j_c3', 'j_c4', 'j_c5'])}</div>
    <div class="card"><h2>${t('j_link')}</h2><p class="desc">${t('j_link_desc')}</p>
      ${steps(['j_l1', 'j_l2', 'j_l3'])}
      <a class="cta sub" href="https://github.com/settings/emails">${t('j_link_cta')}</a></div>
    <div class="card"><h2>${t('j_user')}</h2><p class="desc">${t('j_user_desc')}</p>${checks(['j_u1', 'j_u2', 'j_u3'])}
      <a class="cta sub" href="${repoUrl('/issues/new?template=user-request.yml')}">${t('j_user_cta')}</a></div>
    ${footer()}`;
}

function footer() {
  return `<div class="foot"><p>${t('foot1')}</p>
    <p>${esc(t('foot2', { since: DATA.backfill_since }))} · <a href="widget/">${t('w_link')}</a> · <a href="${repoUrl('')}">${t('source')}</a></p></div>`;
}

// ───────────────────────── 라우팅 ─────────────────────────
function applyChrome() {
  document.documentElement.lang = lang;
  document.querySelectorAll('[data-t]').forEach(el => el.textContent = t(el.dataset.t));
  const sel = document.getElementById('lang');
  sel.innerHTML = LANGS.map(l => `<option value="${l.code}" ${l.code === lang ? 'selected' : ''}>${l.label}</option>`).join('');
}

// ── 주소: 경로 기반 (/u/아이디/, /repos/ …). 페이지마다 미리 만든 HTML이 있고, 없으면 404.html이 같은 앱을 띄운다 ──
const BASE_PATH = new URL(document.baseURI).pathname;
function currentPath() {
  const p = location.pathname.startsWith(BASE_PATH) ? location.pathname.slice(BASE_PATH.length) : '';
  return '/' + decodeURIComponent(p).replace(/index\.html$/, '');
}
// 예전 주소(#/u/아이디 등)로 들어오면 새 주소로 바꾼다
function migrateHash() {
  const h = location.hash.replace(/^#/, '');
  if (!h.startsWith('/')) return;
  let m, to = '';
  if ((m = h.match(/^\/u\/([^/]+)\/all(?:\/(\d+))?$/))) to = `u/${m[1]}/all/${m[2] ? '?p=' + m[2] : ''}`;
  else if ((m = h.match(/^\/u\/([^/]+)$/))) to = `u/${m[1]}/`;
  else if ((m = h.match(/^\/r\/(.+)$/))) to = `r/${decodeURIComponent(m[1])}/`;
  else if (h === '/repos' || h === '/join') to = h.slice(1) + '/';
  history.replaceState(null, '', new URL(to, document.baseURI));
}

function route() {
  if (!DATA) return;
  if (sheet.kind) closeSheet();
  const h = currentPath();
  const m = h.match(/^\/u\/([^/]+)\/(all\/)?$/);
  const repo = h.match(/^\/r\/([^/]+\/[^/]+)\/$/);
  if (!m && !['/repos/', '/join/', '/widget/'].includes(h)) {
    readFilters(new URLSearchParams(location.search));
    if (repo) state.picks.add('r:' + repo[1]);
  }
  const name = m ? 'profile' : h === '/repos/' ? 'repos' : h === '/join/' ? 'join' : h === '/widget/' ? 'widget' : 'rank';
  document.querySelectorAll('.tabs a').forEach(a => a.classList.toggle('on', a.dataset.route === (name === 'profile' ? 'rank' : name)));
  let title = t('title_rank');
  if (m && m[2]) { renderAll(m[1], +(new URLSearchParams(location.search).get('p') || 1)); title = t('all_title', { name: DATA.contributors.find(c => c.k === m[1])?.n || m[1] }); }
  else if (m) { renderProfile(m[1]); title = DATA.contributors.find(c => c.k === m[1])?.n || m[1]; }
  else if (name === 'repos') { renderRepos(); title = t('tab_repos'); }
  else if (name === 'join') { renderJoin(); title = t('tab_join'); }
  else if (name === 'widget') { renderWidget(); title = t('tab_widget'); }
  else { renderRank(); if (repo) title = repo[1]; }
  document.title = name === 'rank' && !repo ? title : `${title} · ${t('brand')}`;
  window.scrollTo(0, 0);
  track('page_view', { page_location: location.href, page_path: location.pathname + location.search, page_title: document.title });
}

// GA가 설정돼 있을 때만 보낸다 (설정은 빌드 때 GA_MEASUREMENT_ID로 넣는다)
const track = (name, params = {}) => { if (typeof window.gtag === 'function') window.gtag('event', name, params); };

// 같은 사이트 안의 링크는 새로 고치지 않고 화면만 바꾼다
document.addEventListener('click', e => {
  const a = e.target.closest('a[href]');
  if (!a || a.target || a.hasAttribute('download') || e.defaultPrevented || e.button || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
  const url = new URL(a.href, document.baseURI);
  if (url.origin !== location.origin || !url.pathname.startsWith(BASE_PATH) || /\.(svg|json|xml|png)$/.test(url.pathname)) return;
  e.preventDefault();
  if (url.href !== location.href) history.pushState(null, '', url);
  route();
});
window.addEventListener('popstate', route);
migrateHash();

applyChrome();
document.getElementById('lang').onchange = e => { lang = e.target.value; save('lang', lang); track('language_change', { language: lang }); applyChrome(); route(); };
fetch('data/ranking.json').then(r => r.json()).then(d => {
  DATA = d;
  COUNTRIES = d.countries || {};
  FIELD = Object.fromEntries(d.fields.flatMap(f => [[f.key, f], ...f.subs.map(sf => [sf.key, sf])]));
  ECO = Object.fromEntries(d.ecosystems.map(e => [e.key, e]));
  route();
}).catch(() => { $view.innerHTML = `<div class="card empty" style="margin-top:24px">${t('data_fail')}</div>`; });
document.addEventListener('keydown', e => { if (e.key === 'Escape' && sheet.kind) closeSheet(); });
