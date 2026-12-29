[English](README.md) · **한국어**

# oss-rank

이 프로젝트는 등록된 오픈소스 레포에 **반영된 기여만** 세서 개발자 순위를 매깁니다. 국가별로 볼 수 있습니다.

사이트: https://dev-jonghoonpark.github.io/oss-rank/

자기 레포에 한 커밋이나 private 기여는 세지 않습니다. 메인테이너가 리뷰하고 받아들인 기여만 셉니다.

## 집계 규칙

| 수집 방식 | 기여 1건 | 대상 |
|---|---|---|
| `pr` | 기본 브랜치에 머지된 PR | GitHub의 머지 버튼으로 반영하는 레포 |
| `commit` | 기본 브랜치의 커밋 (merge 커밋 제외) | 명령줄로 반영하고 PR은 닫기만 하는 레포(Spring, Spark, Node, Kotlin 등), 메일링 리스트·Gerrit 레포(linux, git, postgres, go, chromium) |

- `repos.yml`에 `mode`를 적지 않으면 처음 수집할 때 자동으로 정합니다. 닫힌 PR 중 머지된 PR이 50% 이상이면 `pr`, 아니면 `commit`입니다.
- `merged_label`을 적은 레포는 그 라벨이 붙은 닫힌 PR을 반영된 PR로 셉니다. OpenJDK는 `integrated`, PyTorch는 `Merged` 라벨을 씁니다.
- 작성자가 직접 머지한 PR(셀프 머지)도 셉니다. GitHub에서는 쓰기 권한이 있어야 머지할 수 있으므로, 셀프 머지는 메인테이너가 반영한 기여입니다.
- 다음 기여는 세지 않습니다.
  - 봇의 기여: GitHub App 봇, 이름이 `[bot]`·`-bot`·`-robot`으로 끝나거나 `bot-`으로 시작하는 계정, Google Cloud 서비스 계정(`*.gserviceaccount.com`, Chromium의 자동 롤업 등)이 올린 커밋, 일반 계정으로 만든 자동화 계정 목록
  - 개인 레포 소유자가 자기 레포에 한 기여
  - 기본 브랜치가 아닌 브랜치에 머지된 PR(백포트 등)
- 조직(`orgs`) 항목은 스타 수 기준 이상의 레포만 포함합니다. 아카이브된 레포, 예제·학습용 레포, PR이 한 건도 없는 미러 레포(kubernetes/client-go 등)는 뺍니다.
- `repos.yml`에서 빠진 레포는 기록은 DB에 남기고 집계에서만 뺍니다.

## 기여자 식별

- 기여자 한 명은 GitHub 계정 하나입니다. 커밋 이메일이 GitHub 계정에 인증돼 있으면 GitHub가 그 커밋을 계정에 연결해 주므로, 그 계정의 기여로 합칩니다.
- 연결되지 않은 이메일은 이메일 하나를 기여자 한 명으로 봅니다.
  - 국가는 `UNKNOWN`입니다.
  - 화면에는 커밋 작성자 이름과 최신 커밋 링크만 보이고, 이메일은 내보내지 않습니다.
- 커밋 이메일을 본인 GitHub 계정(Settings → Emails)에 추가하고 인증하면 연동됩니다. 이메일은 비공개로 둬도 됩니다. 연동되지 않은 이메일은 주 1회 다시 확인하고, 연동됐으면 그 이메일의 과거 기여까지 모두 계정으로 옮깁니다.
- 국가는 GitHub 프로필의 location으로 판별합니다(`src/country.rs`). 국가명, 주요 도시, 미국·캐나다 주 약어("Cambridge, MA"), 국기 이모지로 약 90개국을 구분하고, 판별하지 못하면 `UNKNOWN`입니다. 2026-12-20 데이터 기준으로 location이 있는 사용자의 93%가 판별됐습니다. 본인이 요청하면 `users.yml`에서 국가를 직접 지정하거나 랭킹에서 제외합니다.

## 실행

```sh
# 토큰: GITHUB_TOKEN 환경변수, 없으면 `gh auth token`을 씁니다.
cargo build --release

# 레포 일부만 수집 (조직에서 펼친 레포 이름도 됩니다)
./target/release/oss-rank collect --repo apache/kafka --repo openjdk/jdk

# 전체: 수집 → 이메일 연동 확인 → 프로필 갱신 → 레포 메타데이터 갱신 → 사이트 생성
./target/release/oss-rank run --out site --budget-minutes 240

# 결과 확인
python3 -m http.server -d site 8000
```

| 명령 | 설명 |
|---|---|
| `collect` | 증분 수집합니다. 처음 수집하는 레포는 `defaults.backfill_since`부터 받습니다. `--since`로 다시 받을 시작일, `--max-pages`로 레포당 최대 페이지 수를 정합니다(테스트용). |
| `relink` | login이 없는 커밋 이메일이 GitHub 계정에 연동됐는지 확인합니다. |
| `profiles` | 기여자의 이름, location, 아바타를 캐시합니다(7일마다 갱신). |
| `meta` | 레포 설명, 주 언어, 토픽을 갱신합니다(7일마다). |
| `targets` | `repos.yml`의 조직 항목까지 펼친 수집 대상 레포 목록을 출력합니다. |
| `build` | 집계해서 `site/`에 `index.html`과 `data/*.json`을 만듭니다. |
| `run` | 위 단계를 차례로 실행합니다. `--budget-minutes`가 다 되면 페이지 사이에서 멈추고 위치를 저장해, 다음 실행이 그 자리부터 이어 받습니다. 그래서 아주 큰 레포(Chromium)의 첫 수집도 여러 번에 나눠 끝납니다. |

수집 상태는 `state/oss-rank.db`(SQLite)에 저장됩니다. 프로필에는 사람마다 최근 기여를 500건까지 보관합니다.

## 분야와 생태계 (`fields.yml`)

- 분야는 2단계입니다. 큰 분야 12개 아래에 세부 분야가 약 50개 있고, 레포는 세부 분야 1~2개에 속합니다. `큰분야/세부분야` 형식으로 적습니다(예: `data/stream`).
- 레포의 세부 분야는 `repos`에 적은 값을 먼저 쓰고, 없으면 `owner_defaults`, 그다음 GitHub 토픽으로 추정합니다. 셋 다 해당하지 않으면 `other/unclassified`입니다.
- 생태계(Apache 재단, CNCF, 기업 주도 등)는 레포 owner로 정합니다.
- 주 언어는 GitHub가 정한 값을 그대로 씁니다.
- 이름과 설명은 언어 코드별(`ko`, `en`)로 적습니다. 쉼표가 든 값은 따옴표로 감싸야 합니다. 값이 잘리거나 언어가 빠지면 `cargo test`가 실패합니다. `keywords`는 화면 검색에 쓰는 단어이고, 언어와 무관하게 검색됩니다.

## 화면 언어

화면 문구는 `web/index.html`의 `I18N` 사전에 언어별로 들어 있습니다. 언어를 추가하는 방법은 다음과 같습니다.

1. `LANGS`에 `{ code, label, locale }`을 한 줄 추가합니다.
2. `I18N`에 같은 키를 가진 사전을 추가합니다. 빠진 키는 영어, 그다음 한국어로 대신 보여 줍니다.
3. `fields.yml`의 분야와 생태계 이름, 설명에 그 언어 코드를 추가하고, `src/config.rs`의 `LANGS`에도 추가합니다. 국가 이름은 `web/countries.txt`에 추가합니다.

## README 위젯

GitHub 프로필 README용 위젯은 작은 Vercel 함수(`vercel/`)가 주소의 옵션대로 그립니다. GitHub 계정과 연결된 사람이면 누구나 쓸 수 있습니다.

```
<WIDGET_URL>/card.svg?u=<아이디>&theme=light|dark&lang=en|ko&repos=owner/name,…&n=0-3&period=all|12m
<WIDGET_URL>/badge.svg?u=<아이디>&lang=en|ko&period=12m|all
```

| 옵션 | 뜻 |
|---|---|
| `repos` | 보여 줄 레포를 이 순서대로 (최대 3개). 전체 이름이나 owner를 뺀 이름 모두 됩니다. |
| `n` | 몇 개 보여 줄지 (0~3). `repos`가 없으면 기여가 많은 순으로 `n`개. `0`이면 레포 칸 없이 순위만. |
| `period` | 기여를 전체 기간(`all`, 카드 기본값)으로 셀지 최근 12개월(`12m`, 배지 기본값)로 셀지 |

- 빌드가 사람마다 작은 JSON(`data/w/<아이디>.json`)을 만들고, 함수는 사이트에서 그 파일을 읽습니다. 응답은 1시간 동안 캐시됩니다.
- 사이트의 **README 위젯** 페이지(`widget/`)에서 모양, 테마(자동·밝게·어둡게), 언어, 기간, 레포(기여 많은 순 자동 또는 직접 골라 순서 정하기)를 고르면, 같은 렌더러로 그린 미리 보기와 붙여 넣을 코드가 나옵니다. "자동"은 `<picture>`와 `prefers-color-scheme`을 씁니다.
- 배포: Vercel에서 이 레포를 가져와 **Root Directory를 `vercel`**, Framework를 **Other**로 정합니다. 배포 주소를 레포 변수 `WIDGET_URL`에 넣습니다. 데이터를 다른 곳에서 읽으려면 Vercel 환경변수 `DATA_BASE`를 씁니다(선택).
- 테스트: `deno test --allow-env vercel/test/`

## 검색 엔진과 분석

- 모든 페이지가 실제 주소(`u/<아이디>/`, `r/<소유자>/<이름>/`, `repos/`, `join/`, `widget/`)를 가지며, 제목·설명·canonical·Open Graph·JSON-LD가 들어간 HTML로 미리 만들어집니다. 브라우저에서는 같은 앱이 이어받습니다. 미리 만들지 않은 주소(GitHub 계정이 없는 기여자 등)는 `404.html`이 같은 앱을 띄워 보여 주고, 검색 엔진에는 `noindex`로 알립니다.
- `sitemap.xml`에 미리 만든 페이지가 모두 들어 있습니다. Google Search Console에 `<사이트>/sitemap.xml`을 제출합니다.
- 예전 `#/...` 주소는 새 주소로 바뀝니다.
- 아래 값을 레포 **변수**(Settings → Secrets and variables → Actions → Variables)로 넣습니다. 비어 있으면 태그를 넣지 않습니다.

| 변수 | 하는 일 |
|---|---|
| `GA_MEASUREMENT_ID` | Google Analytics 4 측정 ID(`G-…`). 화면이 바뀔 때마다 `page_view`, 그리고 `filter_apply`, `language_change`, `widget_copy` 이벤트를 보냅니다. |
| `WIDGET_URL` | Vercel에 올린 위젯 서버 주소 (예: `https://oss-rank-widget.vercel.app`) |
| `GOOGLE_SITE_VERIFICATION` | Search Console HTML 태그 인증의 `content` 값 |
| `SITE_URL` (환경변수, 선택) | canonical 주소와 sitemap에 쓰는 사이트 주소. 기본값은 `https://<소유자>.github.io/<레포>/` |

## 배포 (GitHub Actions)

`.github/workflows/daily.yml`이 매일 03:17(KST)에 실행됩니다.

1. GitHub Release `state`에서 수집 상태(`oss-rank.db.zst.enc`)를 내려받아 복원합니다(`scripts/state.sh restore`).
2. 테스트를 돌린 뒤 `run`을 실행합니다.
3. 수집 상태를 다시 압축·암호화해 같은 Release에 덮어씁니다(`scripts/state.sh save`).
4. `site/`를 GitHub Pages에 배포합니다.

수집 상태에는 커밋 작성자 이메일이 들어 있습니다. 공개 레포에는 암호화한 파일만 올리고, 키는 레포 시크릿 `STATE_KEY`에 둡니다. 로컬에서 같은 상태를 쓰려면 `STATE_KEY=... scripts/state.sh restore`를 실행합니다.

배포 전에 해 둘 설정:

- Settings → Pages → Source를 **GitHub Actions**로 설정합니다.
- Settings → Secrets에 `STATE_KEY`(수집 상태 암호화 키, 임의의 긴 문자열)를 추가합니다.
- (선택) Settings → Secrets에 `RANK_GITHUB_TOKEN`을 추가합니다. 공개 레포 읽기 권한만 있는 fine-grained 토큰이면 됩니다. 이 시크릿이 없으면 기본 `GITHUB_TOKEN`을 씁니다. 기본 토큰은 GraphQL 한도가 시간당 1,000포인트라서 매일 하는 증분 수집에는 충분하지만, 레포를 한꺼번에 많이 추가하면 소급 수집이 며칠에 걸쳐 나뉩니다.

## 레포 등록 안내

사이트의 **등록 안내** 탭(`#/join`)에도 같은 내용이 있습니다.

### 레포 등록을 요청하려면

1. 아래 등록 기준을 모두 충족하는지 확인합니다.
2. [레포 등록 요청 양식](../../issues/new?template=repo-request.yml)을 작성합니다. 레포 이름(owner/name), 분야, 추천 이유를 적습니다.
3. 운영자가 기준을 확인하고 `repos.yml`과 `fields.yml`에 추가합니다.
4. 다음 날 새벽 갱신 때 반영됩니다. 새로 추가된 레포는 `backfill_since` 이후의 기여까지 거슬러 올라가 집계합니다.

**등록 기준**

- OSI 승인 라이선스를 쓴다.
- 최근 6개월 안에 반영된 기여가 있다.
- 최근 12개월 동안 서로 다른 외부 기여자가 20명 이상이다.
- GitHub PR이나 메일링 리스트에서 공개 리뷰를 거쳐 반영한다.
- 학습용, 예제, awesome-list, 번역 전용 레포가 아니다.

### 운영자가 레포를 추가하는 방법

`repos.yml`의 `repos`에 한 줄, `fields.yml`의 `repos`에 그 레포의 세부 분야를 추가하고 main에 머지합니다.

```yaml
# repos.yml
  - { repo: owner/name }

# fields.yml
  owner/name: [data/stream]
```

- `mode`는 보통 적지 않습니다. 처음 수집할 때 자동으로 정해집니다.
- 머지 버튼 대신 라벨로 반영 여부를 표시하는 레포라면 `merged_label`을 적습니다.
- `repos.yml`에 추가한 뒤 다음 명령으로 수집 방식을 미리 확인할 수 있습니다.

```sh
./target/release/oss-rank collect --repo owner/name --max-pages 1
```

### 내 기록이 이상할 때

- **커밋이 내 계정으로 잡히지 않을 때:** 커밋에 쓴 이메일을 [GitHub 이메일 설정](https://github.com/settings/emails)에 추가하고 인증합니다. 이메일은 비공개로 둬도 되고, 일주일 안에 그 이메일의 지난 기여까지 모두 계정으로 합쳐집니다.
- **국가를 지정하거나 랭킹에서 빠지고 싶을 때:** [국가 지정 · 제외 요청 양식](../../issues/new?template=user-request.yml)을 작성합니다. 요청한 GitHub 계정 본인의 것만 처리하며, 운영자가 `users.yml`에 반영합니다.
