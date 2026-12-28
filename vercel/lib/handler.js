// card.svg / badge.svg 요청을 처리한다. 데이터는 GitHub Pages 사이트의 data/w/<아이디>.json에서 읽는다.
import { card, badge, notFound, parseOptions } from './render.js';

const DATA_BASE = (globalThis.process?.env?.DATA_BASE || 'https://dev-jonghoonpark.github.io/oss-rank/').replace(/\/?$/, '/');
const LOGIN = /^[a-z0-9](?:[a-z0-9-]{0,38})$/;

const svg = (body, status, maxAge) => new Response(body, {
  status,
  headers: {
    'content-type': 'image/svg+xml; charset=utf-8',
    // GitHub 이미지 프록시와 Vercel 캐시가 1시간 동안 쓰고, 그 뒤에도 하루 동안은 옛 그림을 주면서 새로 받는다
    'cache-control': `public, max-age=${maxAge}, s-maxage=${maxAge}, stale-while-revalidate=86400`,
    'x-content-type-options': 'nosniff',
  },
});

export async function handle(request, kind, fetchImpl = fetch) {
  const url = new URL(request.url);
  const opts = parseOptions(url.searchParams, kind);
  const login = (url.searchParams.get('u') || '').trim().toLowerCase();
  if (!LOGIN.test(login)) return svg(notFound(opts.lang, kind), 400, 300);
  const res = await fetchImpl(`${DATA_BASE}data/w/${login}.json`);
  if (!res.ok) return svg(notFound(opts.lang, kind), 404, 3600);
  const data = await res.json();
  return svg(kind === 'badge' ? badge(data, opts) : card(data, opts), 200, 3600);
}
