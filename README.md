# oss-rank

이 프로젝트는 등록된 오픈소스 레포에 **반영된 기여만** 세서 개발자 순위를 매깁니다. 국가별로 볼 수 있고, 첫 대상은 한국입니다.

자기 레포에 한 커밋이나 private 기여는 세지 않습니다. 메인테이너가 리뷰하고 받아들인 기여만 셉니다.

## 집계 규칙

| 수집 방식 | 기여 1건 | 대상 |
|---|---|---|
| `pr` | 기본 브랜치에 머지된 PR | GitHub의 머지 버튼으로 반영하는 레포 |
| `commit` | 기본 브랜치의 커밋 (merge 커밋 제외) | 명령줄로 반영하고 PR은 닫기만 하는 레포(Spring, Spark, Node 등), 메일링 리스트·Gerrit 레포(linux, git, postgres, go) |

- `repos.yml`에 `mode`를 적지 않으면 처음 수집할 때 자동으로 정합니다. 닫힌 PR 중 머지된 PR이 50% 이상이면 `pr`, 아니면 `commit`입니다.
- `merged_label`을 적은 레포는 그 라벨이 붙은 닫힌 PR을 반영된 PR로 셉니다. OpenJDK는 `integrated`, PyTorch는 `Merged` 라벨을 씁니다.
- 다음 기여는 세지 않습니다.
  - 봇의 기여
  - 다른 사람의 승인 리뷰 없이 작성자가 직접 머지한 PR
  - 개인 레포 소유자가 자기 레포에 한 기여
  - 기본 브랜치가 아닌 브랜치에 머지된 PR(백포트 등)
- 조직(`orgs`) 항목은 스타 수 기준 이상의 레포만 포함합니다. 아카이브된 레포, 예제·학습용 레포, PR이 한 건도 없는 미러 레포(kubernetes/client-go 등)는 뺍니다.

## 기여자 식별

- 기여자 한 명은 GitHub 계정 하나입니다. 커밋 이메일이 GitHub 계정에 인증돼 있으면 GitHub가 그 커밋을 계정에 연결해 주므로, 그 계정의 기여로 합칩니다.
- 연결되지 않은 이메일은 이메일 하나를 기여자 한 명으로 봅니다.
  - 국가는 `UNKNOWN`입니다.
  - 화면에는 커밋 작성자 이름과 최신 커밋 링크만 보이고, 이메일은 내보내지 않습니다.
- 커밋 이메일을 본인 GitHub 계정(Settings → Emails)에 추가하고 인증하면 연동됩니다. 이메일은 비공개로 둬도 됩니다. 연동되지 않은 이메일은 주 1회 다시 확인하고, 연동됐으면 그 이메일의 과거 기여까지 모두 계정으로 옮깁니다.
- 국가는 GitHub 프로필의 location으로 판별합니다. 판별 결과는 `KR`, `OTHER`, `UNKNOWN` 중 하나입니다. 본인이 요청하면 `users.yml`에서 국가를 직접 지정하거나 랭킹에서 제외합니다.

## 실행

```sh
# 토큰: GITHUB_TOKEN 환경변수, 없으면 `gh auth token`을 씁니다.
cargo build --release

# 레포 일부만 수집 (조직에서 펼친 레포 이름도 됩니다)
./target/release/oss-rank collect --repo apache/kafka --repo openjdk/jdk

# 전체: 수집 → 이메일 연동 확인 → 프로필 갱신 → 사이트 생성
./target/release/oss-rank run --out site --budget-minutes 240

# 결과 확인
python3 -m http.server -d site 8000
```

| 명령 | 설명 |
|---|---|
| `collect` | 증분 수집합니다. 처음 수집하는 레포는 `defaults.backfill_since`부터 받습니다. `--since`로 다시 받을 시작일, `--max-pages`로 레포당 최대 페이지 수를 정합니다(테스트용). |
| `relink` | login이 없는 커밋 이메일이 GitHub 계정에 연동됐는지 확인합니다. |
| `profiles` | 기여자의 이름, location, 아바타를 캐시합니다(7일마다 갱신). |
| `build` | 집계해서 `site/`에 `index.html`과 `data/*.json`을 만듭니다. |
| `run` | 위 단계를 차례로 실행합니다. `--budget-minutes`가 지나면 새 레포 수집을 멈추고 남은 레포는 다음 실행으로 넘깁니다. |

수집 상태는 `state/oss-rank.db`(SQLite)에 저장됩니다.

## 배포 (GitHub Actions)

`.github/workflows/daily.yml`이 매일 03:17(KST)에 실행됩니다.

1. `data` 브랜치에서 수집 상태(`oss-rank.db.gz`)를 복원합니다.
2. `run`을 실행합니다.
3. 수집 상태를 다시 `data` 브랜치에 저장합니다. 커밋 하나를 덮어쓰는 방식이라 히스토리가 쌓이지 않습니다.
4. `site/`를 GitHub Pages에 배포합니다.

배포 전에 해 둘 설정:

- Settings → Pages → Source를 **GitHub Actions**로 설정합니다.
- Settings → Secrets에 `RANK_GITHUB_TOKEN`을 추가합니다. 공개 레포 읽기 권한만 있는 토큰이면 됩니다. 이 토큰이 없으면 기본 `GITHUB_TOKEN`을 쓰는데, GraphQL 한도가 낮아 수집이 느립니다.

## 레포 등록

이슈의 **레포 등록 요청** 양식으로 요청을 받습니다. 운영자가 등록 기준을 확인한 뒤 `repos.yml`에 추가합니다.
