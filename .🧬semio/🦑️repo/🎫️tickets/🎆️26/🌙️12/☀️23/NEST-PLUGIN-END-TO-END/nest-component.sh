#!/bin/sh
# 🧩️ Builds the nest browser component and its descriptor in the build copy ~/.rb/nest on both nest build locks, with the options of Remodel's component build so compiled units are shared. Usage (repo root): sh <this file> [release|wasm-prototype] [--take-nest|--nest-only|--keep]   With --take-nest the copy first takes the current nest sources; with --keep it is built exactly as the last build left it.
ticket="$(cd "$(dirname "$0")" && pwd)"
remodel="$ticket/../../../🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$NEST_LOCKED" ] || NEST_LOCKED=1 exec /usr/bin/lockf -k "$ticket/nest-turn.lock" /usr/bin/lockf -k "$remodel/🗑️generated/build.lock" sh "$0" "$@"
bun=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
copy="$HOME/.rb/nest"
mode="${1:-release}"
cd "$ticket/../../../../../../.." || exit 2
[ -d "✏️s/🔌️plugins/🪺️nest" ] || { echo "not the repo root: $PWD"; exit 2; }
if [ "$2" != --keep ]; then
  sh "$ticket/nest-fixes-present.sh" || exit 3
  "$bun" "$ticket/nest-schema-index.mjs" || exit 3
  python3 -I "$ticket/nest-overlay.py" $2 || exit 3
  python3 -I "$remodel/🐍️playground-crates.py" "$copy" || exit 3
fi
cd "$copy" || exit 2
export LC_ALL=en_US.UTF-8 PATH="$(dirname "$bun"):$PATH" SEMIO_WORKSPACE_ROOT="$copy" BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_LANGUAGE=en
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioBuild/state
own="$ticket"; ticket="$remodel"
. "$ticket/🐍️build-store.sh"
ticket="$own"
export SEMIO_PLUGIN_SYMBOLS=0 SEMIO_BUILD_MODE="$([ "$mode" = release ] && echo release || echo prototype)" CARGO_BUILD_JOBS=3 SEMIO_BUILD_PARALLEL=2 SEMIO_COMPILER_PARALLELISM=2
echo "lock taken $(date +%T)"
exec "$bun" ./📜️script.ts components describe nest --profile "$mode" --facet browser --snapshot-sources
