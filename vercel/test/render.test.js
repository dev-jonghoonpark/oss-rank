// deno test vercel/test/  (Vercel 함수가 쓰는 렌더링·옵션 처리 확인)
import { card, badge, notFound, parseOptions, pickRepos, num } from '../lib/render.js';
import { handle } from '../lib/handler.js';

const data = {
  l: 'jane', n: 'Jane <Doe>', c: 'KR', cn: { en: 'South Korea', ko: '한국' }, rg: 42, rc: 1, c12: 1234, call: 5678,
  repos: [['spring-projects/spring-ai', 0, 36], ['openjdk/jdk', 17, 20], ['envoyproxy/envoy', 1, 1], ['oracle/graal', 0, 1]], up: '2026-12-28',
};
const opts = (q, kind) => parseOptions(new URLSearchParams(q), kind);
const eq = (a, b, m) => { if (JSON.stringify(a) !== JSON.stringify(b)) throw new Error(`${m}: ${JSON.stringify(a)} != ${JSON.stringify(b)}`); };

Deno.test('숫자 구분자', () => { eq(num(1234567), '1,234,567', 'num'); eq(num(12), '12', 'num'); });

Deno.test('기본: 전체 기간 기여가 많은 순 3개', () => {
  eq(pickRepos(data, opts('')).map(r => r.name), ['spring-projects/spring-ai', 'openjdk/jdk', 'envoyproxy/envoy'], 'auto');
});
Deno.test('n으로 1개·2개·0개', () => {
  eq(pickRepos(data, opts('n=1')).length, 1, 'n=1');
  eq(pickRepos(data, opts('n=2')).length, 2, 'n=2');
  eq(pickRepos(data, opts('n=0')).length, 0, 'n=0');
  eq(pickRepos(data, opts('n=9')).length, 3, 'n 최대 3');
});
Deno.test('repos로 고른 순서가 우선순위', () => {
  eq(pickRepos(data, opts('repos=openjdk/jdk,spring-ai')).map(r => r.name), ['openjdk/jdk', 'spring-projects/spring-ai'], 'order');
  eq(pickRepos(data, opts('repos=graal,jdk&n=1')).map(r => r.name), ['oracle/graal'], 'n limits picked');
  eq(pickRepos(data, opts('repos=nope,jdk')).map(r => r.name), ['openjdk/jdk'], '없는 레포는 건너뜀');
  eq(pickRepos(data, opts('repos=jdk,openjdk/jdk')).length, 1, '중복 제거');
});
Deno.test('최근 12개월 기준이면 그 기간 기여가 없는 레포는 빠진다', () => {
  eq(pickRepos(data, opts('period=12m')).map(r => [r.name, r.count]), [['openjdk/jdk', 17], ['envoyproxy/envoy', 1]], '12m');
});
Deno.test('카드: 이스케이프, 레포 없으면 좁은 카드', () => {
  const s = card(data, opts('lang=ko&theme=dark'));
  if (!s.includes('Jane &lt;Doe&gt;') || s.includes('Jane <Doe>')) throw new Error('escape');
  if (!s.includes('한국 순위') || !s.includes('#42')) throw new Error('labels');
  if (!card(data, opts('n=0')).includes('width="290"')) throw new Error('n=0 narrow');
});
Deno.test('배지와 없는 사용자', () => {
  if (!badge(data, opts('', 'badge')).includes('#42 · 1,234')) throw new Error('badge 기본은 최근 12개월');
  if (!badge(data, opts('period=all', 'badge')).includes('5,678')) throw new Error('badge all');
  if (!notFound('ko', 'badge').includes('아직 랭킹에 없어요')) throw new Error('notFound');
});
Deno.test('요청 처리: 잘못된 아이디 400, 없는 사용자 404, 있으면 SVG와 캐시 헤더', async () => {
  const fake = async url => url.endsWith('/jane.json') ? new Response(JSON.stringify(data)) : new Response('no', { status: 404 });
  eq((await handle(new Request('https://x/card.svg?u=../etc'), 'card', fake)).status, 400, 'bad login');
  eq((await handle(new Request('https://x/card.svg?u=ghost'), 'card', fake)).status, 404, 'missing');
  const ok = await handle(new Request('https://x/card.svg?u=Jane&repos=jdk&n=1'), 'card', fake);
  eq(ok.status, 200, 'ok'); eq(ok.headers.get('content-type'), 'image/svg+xml; charset=utf-8', 'type');
  if (!ok.headers.get('cache-control').includes('s-maxage=3600')) throw new Error('cache');
  const body = await ok.text(); if (!body.includes('>jdk<') || body.includes('spring-ai')) throw new Error('picked repo only');
});
