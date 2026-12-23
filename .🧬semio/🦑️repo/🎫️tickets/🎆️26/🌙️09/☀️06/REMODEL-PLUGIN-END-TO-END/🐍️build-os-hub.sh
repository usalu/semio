#!/bin/sh
# 🛰️ Release os-hub in the playground copy, with the environment of 🐍️playground-component.sh. Usage (repo root): sh <this file> [--check]
ticket="$(cd "$(dirname "$0")" && pwd)"
out="$ticket/🗑️generated"
bun=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
copy="${SEMIO_PLAYGROUND_COPY:-$HOME/.rb/pg}"
mkdir -p "$out"
cd "$copy" || exit 2
export PATH="$(dirname "$bun"):$PATH" SEMIO_WORKSPACE_ROOT="$copy" BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_LANGUAGE=en
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioBuild/state
. "$ticket/🐍️build-store.sh"
export SEMIO_BUILD_MODE=release CARGO_BUILD_JOBS="${SEMIO_ACCEPTANCE_JOBS:-1}" SEMIO_BUILD_PARALLEL="${SEMIO_ACCEPTANCE_JOBS:-1}" SEMIO_COMPILER_PARALLELISM="${SEMIO_ACCEPTANCE_JOBS:-1}"
if [ "$1" = --check ]; then exec "$bun" build "$ticket/🐍️build-os-hub.ts" --no-bundle >/dev/null; fi
# 🌳️ A process and every descendant of it, so a disk stop ends only this build's compilers.
tree() { for child in $(pgrep -P "$1"); do tree "$child"; done; echo "$1"; }
# ✋️ While 🗑️generated/os-hub.wait exists, the remodel component build that ends after it goes first.
while [ -f "$out/os-hub.wait" ]; do
  log="$out/playground/recut-build-release.log"
  if [ "$log" -nt "$out/os-hub.wait" ] && grep -q "component build exit" "$log"; then rm "$out/os-hub.wait"; else sleep 30; fi
done
started=$(date +%s)
nice -n 15 "$bun" "$ticket/🐍️build-os-hub.ts" > "$out/os-hub-build.log" 2>&1 &
build=$!
while kill -0 "$build" 2>/dev/null; do
  if [ "$(df -g / | awk 'NR==2 {print $4}')" -lt "${SEMIO_DISK_FLOOR_GB:-14}" ]; then echo "disk below the floor, stopping the os-hub build"; kill -TERM $(tree "$build") 2>/dev/null; wait "$build"; exit 4; fi
  sleep 20
done
wait "$build"
status=$?
echo "os-hub build exit $status after $(($(date +%s) - started)) s, $(df -g / | awk 'NR==2 {print $4}') GB free ($(date '+%F %T'))"
[ "$status" = 0 ] || tail -60 "$out/os-hub-build.log"
exit $status
