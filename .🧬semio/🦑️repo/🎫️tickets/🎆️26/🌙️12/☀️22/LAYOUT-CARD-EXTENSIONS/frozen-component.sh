#!/bin/sh
# 🧊️ Builds and describes the Layout component in the frozen workspace ~/.lfz with this Mac's shared build state: frozen-component.sh release|wasm-prototype
[ -n "$FROZEN_SLOT" ] || { export FROZEN_SLOT=1; exec lockf -k "$HOME/.lfb/slot" sh "$0" "$@"; }
T=$(cd "$(dirname "$0")" && pwd); LIVE=$(cd "$T/../../../../../../.." && pwd); F="$HOME/.lfz"; MODE=${1:-release}; LOG="$T/🗑️generated/component-$MODE.log"
B=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1); sh "$T/frozen.sh" | sed 's/^/overlay /'
cd "$F" || exit 1
export LC_ALL=en_US.UTF-8 PATH="$(dirname "$B"):$PATH" SEMIO_WORKSPACE_ROOT="$F" BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_LANGUAGE=en
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY="$LIVE/.cache" SEMIO_PLUGIN_SYMBOLS=0 SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT="$LIVE" REPO_ROOT="$F"
export SEMIO_BUILD_MODE=$([ "$MODE" = release ] && echo release || echo prototype)
(cd "$LIVE/.cache/b/p/m" && while [ -d "/proc/$$" ] || kill -0 $$ 2>/dev/null; do sleep 5; done) & HOLD=$!
"$B" ./📜️script.ts components describe layout --profile "$MODE" --facet browser --snapshot-sources > "$LOG" 2>&1
CODE=$?; kill $HOLD 2>/dev/null; echo "component exit $CODE at $(date +%T)"; grep -aoE 'could not compile `[^`]+`' "$LOG" | sort -u; [ $CODE = 0 ] || python3 -I "$T/why.py" "$LOG" | cut -c1-1200; grep -ao 'plugin assembly failed.*' "$LOG" | head -1 | cut -c1-900; exit $CODE
