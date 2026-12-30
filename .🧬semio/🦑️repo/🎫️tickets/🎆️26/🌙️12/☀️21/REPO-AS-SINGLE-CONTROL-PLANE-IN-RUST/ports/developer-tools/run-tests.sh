#!/bin/sh
# 🧪️ Runs test files (relative to the library) under one acquisition of the ticket lock, each in its own process, without network: sh run-tests.sh <file>…; a file prefixed "before:" loads the sources as before the download gate.
here="$(cd "$(dirname "$0")" && pwd)"
ticket="$(dirname "$(dirname "$here")")"
root="$(cd "$ticket/../../../../../../.." && pwd)"
if [ "${DT_LOCKED:-}" != 1 ]; then DT_LOCKED=1 exec sh "$ticket/one-at-a-time.sh" sh "$0" "$@"; fi
bun="$(find "$HOME/Library/Caches/semio/runtimes/bun" -name bun -type f | head -1)"
scratch="$ticket/🗑️generated/dt-tests"
mkdir -p "$scratch/capacity" "$scratch/artifacts"
export HTTP_PROXY=http://127.0.0.1:9 HTTPS_PROXY=http://127.0.0.1:9 NO_PROXY=127.0.0.1,localhost,::1 CARGO_NET_OFFLINE=true UV_OFFLINE=1 SEMIO_REPO_SELF_REINSTALL=off SEMIO_HOST_CAPACITY_DIRECTORY="$scratch/capacity" SEMIO_TEST_ARTIFACT_DIR="$scratch/artifacts"
cd "$root/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library" || exit 1
for file in "$@"; do
  echo "== $file"
  case "$file" in
    before:*) "$bun" test --no-install --timeout 60000 --preload "$here/before-gate.ts" "./${file#before:}" > "$scratch/last.log" 2>&1 ;;
    *) "$bun" test --no-install --timeout 60000 "./$file" > "$scratch/last.log" 2>&1 ;;
  esac
  grep -E "^before-gate|^\(fail\)|^ *[0-9]+ (pass|fail|skip)|^error" "$scratch/last.log" | sort -u | cut -c1-220 | head -14
done
