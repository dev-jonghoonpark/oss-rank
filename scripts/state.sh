#!/usr/bin/env bash
# 수집 상태(SQLite)를 압축·암호화해 GitHub Release "state"에 보관하고 되살린다.
#
# 수집 상태에는 커밋 작성자 이메일이 들어 있다. 화면에는 내보내지 않는 정보라서
# 공개 레포에는 암호화한 파일만 올린다. 키는 레포 시크릿 STATE_KEY에 있다.
#
#   STATE_KEY=... scripts/state.sh restore   # Release → state/oss-rank.db
#   STATE_KEY=... scripts/state.sh save      # state/oss-rank.db → Release
set -euo pipefail

cmd=${1:?사용법: state.sh restore|save}
repo=${GITHUB_REPOSITORY:-dev-jonghoonpark/oss-rank}
db=${DB:-state/oss-rank.db}
tag=state
asset=oss-rank.db.zst.enc
: "${STATE_KEY:?STATE_KEY 환경변수가 필요합니다}"
enc=(openssl enc -aes-256-cbc -pbkdf2 -iter 200000 -pass env:STATE_KEY)

case $cmd in
  restore)
    mkdir -p "$(dirname "$db")"
    tmp=$(mktemp -d)
    if gh release download "$tag" -R "$repo" -p "$asset" -D "$tmp" 2>/dev/null; then
      "${enc[@]}" -d -in "$tmp/$asset" | zstd -dqf -o "$db"
      echo "수집 상태 복원: $(du -h "$db" | cut -f1)"
    else
      echo "저장된 수집 상태가 없어 처음부터 수집합니다"
    fi
    ;;
  save)
    [ -f "$db" ] || { echo "$db 가 없어 저장하지 않습니다"; exit 0; }
    python3 -c "import sqlite3, sys; c = sqlite3.connect(sys.argv[1]); c.execute('PRAGMA wal_checkpoint(TRUNCATE)'); c.close()" "$db"
    tmp=$(mktemp -d)
    zstd -19 -T0 -q -c "$db" | "${enc[@]}" -salt -out "$tmp/$asset"
    if ! gh release view "$tag" -R "$repo" >/dev/null 2>&1; then
      gh release create "$tag" -R "$repo" --prerelease --latest=false --title "수집 상태 (암호화)" \
        --notes "매일 수집 워크플로가 쓰는 수집 상태입니다. 암호화돼 있으며 사이트에는 필요하지 않습니다."
    fi
    gh release upload "$tag" -R "$repo" "$tmp/$asset" --clobber
    echo "수집 상태 저장: $(du -h "$tmp/$asset" | cut -f1)"
    ;;
  *)
    echo "알 수 없는 명령: $cmd" >&2; exit 2
    ;;
esac
