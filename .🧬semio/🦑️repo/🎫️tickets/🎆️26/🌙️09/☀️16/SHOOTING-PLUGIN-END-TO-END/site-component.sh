#!/bin/sh
# 🧩️ Compiles the Shooting component and its descriptor in the build copy, straight from its frozen sources. Compile units may come from the fleet; SHOOTING_FLEET=off keeps them on this machine. A small memory grant is admitted at once, a large one starves behind fleet jobs; without --cpu the grant allows one compiler only. Usage (repo root): sh <this file> [release|wasm-prototype]
[ -n "$SHOOTING_GRANTED" ] || SHOOTING_GRANTED=1 exec repo --language=en capacity run --memory="${SHOOTING_BUILD_MEMORY:-1200}" --cpu="${SHOOTING_BUILD_CORES:-6}" -- sh "$0" "$@"
live="$PWD"; copy="$HOME/.rb/shooting"; mode="${1:-release}"
ticket="$(cd "$(dirname "$0")" && pwd)"
bun="$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
log="$ticket/🗑️generated/site-component-$mode.log"
cd "$copy" || exit 2
python3 -I "$ticket/site-stubs.py" "$copy" || exit 3
python3 -I "$ticket/site-frozen-source.py" "$copy" || exit 3
export LC_ALL=en_US.UTF-8 PATH="$(dirname "$bun"):$PATH" SEMIO_WORKSPACE_ROOT="$copy" BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_LANGUAGE=en
[ "$SHOOTING_FLEET" = off ] && export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off SEMIO_OFFLOAD=never
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY="$live/.cache" SEMIO_PLUGIN_SYMBOLS=0
export SEMIO_BUILD_MODE="$([ "$mode" = release ] && echo release || echo prototype)" CARGO_BUILD_JOBS=6 SEMIO_BUILD_PARALLEL=6 SEMIO_COMPILER_PARALLELISM=6
"$bun" ./📜️script.ts components describe shooting --profile "$mode" --facet browser > "$log" 2>&1
code=$?
echo "component build exit $code ($(date '+%F %T'))" | tee -a "$log"
exit $code
