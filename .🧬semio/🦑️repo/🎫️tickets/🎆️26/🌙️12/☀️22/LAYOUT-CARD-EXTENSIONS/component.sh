#!/bin/sh
# 🧩️ Builds and describes the Layout component from a source snapshot: component.sh release|wasm-prototype
T=$(cd "$(dirname "$0")" && pwd); cd "$T/../../../../../../.." || exit 1; MODE=${1:-release}; LOG="$T/🗑️generated/component-$MODE.log"
BUILD=$([ "$MODE" = release ] && echo release || echo prototype)
SEMIO_OFFLOAD=never SEMIO_PLUGIN_SYMBOLS=0 SEMIO_BUILD_MODE=$BUILD repo --language=en ./📜️script.ts components describe layout --profile "$MODE" --facet browser --snapshot-sources > "$LOG" 2>&1
CODE=$?; echo "component exit $CODE at $(date +%T)"; grep -aoE 'could not compile `[^`]+`' "$LOG" | sort -u; [ $CODE = 0 ] || python3 -I "$T/why.py" "$LOG" | cut -c1-900; grep -ao 'plugin assembly failed.*' "$LOG" | head -1 | cut -c1-900; exit $CODE
