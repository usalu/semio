#!/bin/sh
# 🧩️ Copies the live remodel and stdio sources into the playground copy and builds the release remodel web component with its descriptor there. Held sources (~/.rb/holds) replace their live files. Usage (repo root): sh <this file>
# Serve it afterwards with: sh <ticket>/🐍️playground-serve.sh release
# Unit cache: no switch raises its cap. SEMIO_CACHE_BUDGET_BYTES and --budget size only the machine budget (lane pool);
# the cap of ~/.cache/semio/cas is store + free - reserve, at least 1 GiB (casEffectiveCapBytesV1 reads no environment), so it
# stays at 1 GiB below about 41 GiB free. What keeps compiled units is the lane itself: the newest free lane of the same crate
# set under /Volumes/SemioBuild/state/b/r/m/u/l is taken warm, and the pool trims the least recently used lanes first.
live="$PWD"
ticket="$(cd "$(dirname "$0")" && pwd)"
out="$ticket/🗑️generated/playground"
bun=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
copy="${SEMIO_PLAYGROUND_COPY:-$HOME/.rb/pg}"
mkdir -p "$out"
suffix="$([ "${SEMIO_PLAYGROUND_MODE:-release}" = release ] || echo "-$SEMIO_PLAYGROUND_MODE")"
if [ "$SEMIO_PLAYGROUND_REFRESH" != off ]; then python3 "$ticket/🐍️playground-copy.py" "$copy" || exit 3; fi
python3 -I "$ticket/🐍️playground-crates.py" "$copy" || exit 3
cd "$copy" || exit 2
export PATH="$(dirname "$bun"):$PATH" SEMIO_WORKSPACE_ROOT="$copy" BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_LANGUAGE=en
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioBuild/state
. "$ticket/🐍️build-store.sh"
# 🔬️ SEMIO_PLUGIN_SYMBOLS=1 would keep function names, but the compiler-argument policy still refuses its `-C strip=none`, so it is off.
export SEMIO_PLUGIN_SYMBOLS="${SEMIO_PLUGIN_SYMBOLS:-0}"
mode="${SEMIO_PLAYGROUND_MODE:-release}"
export SEMIO_BUILD_MODE="$mode" CARGO_BUILD_JOBS=3 SEMIO_BUILD_PARALLEL=2 SEMIO_COMPILER_PARALLELISM=2
if [ -n "${SEMIO_PLAYGROUND_SNAPSHOT_ROOT:-}" ]; then
  set -- --snapshot-root "$SEMIO_PLAYGROUND_SNAPSHOT_ROOT"
else
  set -- --snapshot-sources
fi
until [ "$(vm_stat | awk '/page size of/ {size=$8} /Pages (free|inactive|purgeable)/ {gsub("\\.", "", $NF); pages+=$NF} END {print int(pages*size/1048576)}')" -ge 5120 ]; do
  echo "waiting for 5 GB of free memory"
  sleep 15
done
{ "$bun" ./📜️script.ts components describe remodel --profile "$([ "$mode" = release ] && echo release || echo wasm-prototype)" --facet browser "$@" 2>&1; echo $? > "$out/component-build$suffix.status"; } | perl -MPOSIX -pe 'BEGIN { $| = 1 } print strftime("%T ", localtime)' > "$out/component-build$suffix.log"
status=$(cat "$out/component-build$suffix.status")
echo "component build exit $status ($(date '+%F %T'))"
[ "$status" != 0 ] || [ "$mode" != release ] || [ "$copy" != "$HOME/.rb/pg" ] || sh "$ticket/🐍️playground-stop.sh" || exit 6
exit $status
