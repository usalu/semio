#!/bin/sh
# 🎟️ Turn 5 in one place: sh turn5.sh check | apply --apply | rust | ts [before|after]
here="$(cd "$(dirname "$0")" && pwd)"
ticket="$(dirname "$(dirname "$here")")"
cd "${TURN5_ROOT:-/Users/ueli/Documents/semio}" || exit 2
S=/private/tmp/claude-501/s/021920679700/scratchpad
out="$ticket/🗑️generated/turn5"; mkdir -p "$out"
before="lost-restored/named-repository-build-areas ports/cache-gc/warden-idle-law-and-git-fsmonitor-law"
patches="ports/workspace-cleanup/native-backends ports/run-folder-listing/run-folder lost-restored/real-git-guard-rust-refusal ports/snapshot-lane/real-git-guard-rust-helper.rebased ports/generations-schema/corrected/a ports/generations-schema/corrected/b ports/generations-schema/corrected/c ports/generations-schema/corrected/d ports/snapshot-lane/generations-schema-admission-fixture ports/snapshot-lane/git-fsmonitor-law-named-starts ports/snapshot-lane/package ports/snapshot-lane/wiring ports/snapshot-identity/changes ports/snapshot-workers/changes ports/sync-chain/00-test-isolation ports/snapshot-lane/compile-fixes ports/nfc/nfc ports/snapshot-lane/root-link ports/snapshot-lane/refused-capacity"
# 🩹️ Applies one patch below the current folder, or says that the tree already holds it.
apply_one() {
  if patch -p1 -R -f -F0 --dry-run < "$ticket/$1.patch" >/dev/null 2>&1; then echo "$1 already in the tree"
  elif patch -p1 -f --dry-run --no-backup-if-mismatch < "$ticket/$1.patch" >/dev/null 2>&1; then patch -p1 -f -s --no-backup-if-mismatch < "$ticket/$1.patch" && echo "$1 ok"
  else echo "$1 FAIL"; return 1; fi
}
P="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot"
files() { for p in $before $patches; do cat "$ticket/$p.patch"; done | grep -E '^(---|\+\+\+) [ab]/' | cut -c7- | cut -f1 | sort -u; }
case "$1" in
check)
  mini="$S/turn5-check"; rm -rf "$S/turn5-check"; mkdir -p "$mini"
  files | while IFS= read -r f; do [ -f "$f" ] && mkdir -p "$mini/$(dirname "$f")" && cp -c "$f" "$mini/$f"; done
  cd "$mini" || exit 2
  for p in $before $patches; do apply_one "$p" || exit 1; done ;;
apply)
  [ "$2" = --apply ] || { echo "writes to the live tree only with --apply"; exit 2; }
  sh "$0" check || exit 1
  cp Cargo.lock "$out/Cargo.lock.before"
  for p in $before $patches; do apply_one "$p" || exit 1; done
  CARGO_NET_OFFLINE=true cargo update --workspace --offline && CARGO_NET_OFFLINE=true cargo update --workspace --locked --offline || exit 1
  diff "$out/Cargo.lock.before" Cargo.lock; exit 0 ;;
rust)
  JOBS=2 sh "$S/ntc.sh" turn5-lane repo-snapshot-lane repo-source-inventory repo-outcome
  JOBS=2 sh "$S/ntc.sh" turn5-startup "=semio-framework-repo-cli --test native-startup" ;;
ts)
  home="$S/turn5-home"; mkdir -p "$home/fleet" "$home/capacity"
  printf '{"version":1,"atMs":%s000}' "$(date +%s)" > "$home/fleet/ensure.json"
  bun="$(ls /Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a*/bun)"
  interop=""; worker=""
  if [ "$2" != before ]; then
    interop="$(find "$S/native" -type f -name snapshot-advance-interop 2>/dev/null | head -1)"
    worker="$(find "$S/native" -type f -name repo -perm -u+x 2>/dev/null | head -1)"
  fi
  set --
  for f in ⏩️advance/🧪️tests/🟦️.ts ⏩️advance/🧪️tests/📡️feed.test.ts ⏩️advance/🧪️tests/🧷️linked.test.ts ⏩️advance/🧪️tests/batch-acquire.test.ts ⏩️advance/🧪️tests/empty-directories.test.ts \
    ⏭️advance/🧪️tests/🟦️.test.ts ⏭️advance/🚪️worker/🧪️tests/🟦️.test.ts 🩹️apply/🧪️tests/🟦️.test.ts 🩹️apply/🧪️tests/🕰️rewritten/🟦️.test.ts 🫚️roots/🧪️tests/🟦️.test.ts \
    📋️inventory/🧪️tests/🟦️.ts 🥂️bless/🧪️tests/🟦️.ts 🧪️tests/🟦️.ts 🧪️tests/🤝️shared-generation/🟦️.ts 🧪️tests/🔒️lane-in-use/🟦️.ts; do
    [ -f "$P/$f" ] && set -- "$@" "./$P/$f"
  done
  for f in $(files | grep -E '(\.test\.ts|🧪️tests/.*🟦️\.ts)$' | grep -v '📸️snapshot/'); do
    [ -f "$f" ] && set -- "$@" "./$f"
  done
  sh "$ticket/one-at-a-time.sh" env -u SEMIO_SNAPSHOT_ADVANCE_INTEROP -u SEMIO_TEST_SNAPSHOT_WORKER -u SEMIO_TOOL_SOURCE_SNAPSHOT -u SEMIO_SOURCE_SNAPSHOT -u SEMIO_SCRIPT_PROCESS_INVOCATION \
    HOME="$home" SEMIO_FLEET_MESH_DIR="$home/fleet/mesh" SEMIO_HOST_CAPACITY_DIRECTORY="$home/capacity" SEMIO_REPO_SELF_REINSTALL=off SEMIO_REPO_DOWNLOADS=off GIT_CEILING_DIRECTORIES="$S" SEMIO_TEST_PYTHON_BINARY="${SEMIO_TEST_PYTHON_BINARY:-/Users/ueli/Documents/semio/.venv/bin/python}" \
    ${interop:+"SEMIO_SNAPSHOT_ADVANCE_INTEROP=$interop"} ${worker:+"SEMIO_TEST_SNAPSHOT_WORKER=$worker"} "$bun" test "$@" ;;
*) echo "usage: sh turn5.sh check | apply --apply | rust | ts [before|after]"; exit 2 ;;
esac
