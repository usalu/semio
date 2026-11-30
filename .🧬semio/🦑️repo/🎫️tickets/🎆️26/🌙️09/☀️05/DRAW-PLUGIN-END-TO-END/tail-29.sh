#!/bin/sh
# 🏁️ Runs the blank-switch matrix, both journeys and the Viewer attestation against an already staged component and an already served Draw instance whose URL comes from the dev serve log.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
G="$T/🗑️generated"
RUN="$1"
URL=${SERVED_URL:-http://127.0.0.1:$(tr -dc 0-9 < "$G/serve-current-port.txt")}
URL="${URL%/}/"
S="$G/final-$RUN.status"
say() { echo "[DEBUG] $* $(date +%T)" | tee -a "$S"; }
say serving "$URL"
SHA=$(repo tools exec --light bun -- -e'console.log((await Bun.file(".cache/b/p/m/browser/prototype/modules/🖍️draw/🧾️receipt.json").json()).wasmSha256)')
say sha "$SHA"
PLAYWRIGHT_BROWSERS_PATH="$PWD/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright" sh "$T/blank-switch-matrix.sh" "$RUN" "artifact,select,inspection,catalogue,artifact2" 0 8 "$URL" > "$G/final-$RUN-matrix.log" 2>&1
say matrix "$(grep -c 'OK blank' "$G/final-$RUN-matrix.log")/8"
repo tools exec --light bun -- "$T/attest-draw-journeys-26.ts" "j$RUN" "$SHA" "$URL" run > "$G/final-$RUN-journeys.log" 2>&1
say journeys exit $?
repo tools exec --light bun -- "$T/attest-draw-journeys-26.ts" "v$RUN" "$SHA" "$URL" viewer > "$G/final-$RUN-viewer.log" 2>&1
say viewer exit $?
say done
