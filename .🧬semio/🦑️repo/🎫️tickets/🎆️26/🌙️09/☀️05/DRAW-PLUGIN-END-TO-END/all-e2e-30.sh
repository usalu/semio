#!/bin/sh
# 🏁️ Waits for the granted Draw component build, stages it under a capacity grant, serves it, then runs every Draw browser journey (attestation, viewer, blank-switch, layers, tools, io) in en and de.
cd "$(dirname "$0")/../../../../../../.."
PHASE="${2:-all}"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
G="$T/🗑️generated"
RUN="${1:-g30}"
S="$G/e2e-$RUN.status"
say() { echo "[DEBUG] $* $(date +%T)" | tee -a "$S"; }
until grep -q "built" "$G/granted-$RUN.status" 2>/dev/null; do grep -q "attempt 12" "$G/granted-$RUN.status" 2>/dev/null && { say build exhausted; exit 1; }; sleep 20; done
say built
repo capacity run --memory=3000 --cpu=2 -- sh "$T/draw-stage-26.sh" "$RUN" >> "$G/e2e-$RUN-stage.log" 2>&1 || { say stage failed; exit 1; }
say staged
nohup repo capacity run --memory=1500 --cpu=1 --jobs=1 -- sh "$T/serve-draw-native.sh" > "$G/e2e-$RUN-serve.log" 2>&1 &
echo $! > "$G/e2e-$RUN-serve.pid"
URL=""
for i in $(seq 1 120); do
  URL=$(cat "$G"/e2e-$RUN-serve.log $(ls -t "$G"/draw-native-serve-*.log 2>/dev/null | head -1) 2>/dev/null | grep -aohE 'http://127\.0\.0\.1:[0-9]+' | tail -1)
  [ -n "$URL" ] && [ "$(curl -s -o /dev/null -w '%{http_code}' --max-time 3 "$URL/")" = 200 ] && break
  URL=""; sleep 5
done
[ -n "$URL" ] || { say serve failed; exit 1; }
URL="$URL/"; echo "$URL" > "$G/e2e-$RUN.url"
say serving "$URL"
export PLAYWRIGHT_BROWSERS_PATH="$PWD/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright"
SHA=$(repo tools exec --light bun -- -e'console.log((await Bun.file(".cache/b/p/m/browser/prototype/modules/🖍️draw/🧾️receipt.json").json()).wasmSha256)')
say sha "$SHA"
J() { name="$1"; shift; repo capacity run --memory=1500 --cpu=1 -- "$@" > "$G/e2e-$RUN-$name.log" 2>&1; say "$name exit $?"; }
J attest repo tools exec --light bun -- "$T/attest-draw-journeys-26.ts" "j$RUN" "$SHA" "$URL" run
J viewer repo tools exec --light bun -- "$T/attest-draw-journeys-26.ts" "v$RUN" "$SHA" "$URL" viewer
for L in en de; do
  J "layers-$L" repo tools exec --light bun -- "$T/journey-layers-arrange-28.mjs" --serve "$URL" --locale "$L" --output "$G/e2e-$RUN-layers-$L"
  J "tools-$L" repo tools exec --light bun -- "$T/journey-tools-keyboard-28.mjs" "$L" "${URL}?plugin=draw"
  J "io-$L" repo tools exec --light bun -- "$T/journey-io-viewer-28.mjs" "$URL" "$L" "$G/e2e-$RUN-io-$L"
done
J matrix sh "$T/blank-switch-matrix.sh" "$RUN" "artifact,select,inspection,catalogue,artifact2" 0 8 "$URL"
say done
