#!/bin/sh
# 🧭️ Runs every Draw browser journey (attestation, viewer, layers, tools, io in en and de, blank-switch matrix) against one already-served Draw URL.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
G="$T/🗑️generated"
RUN="$1"; URL="$2"
S="$G/e2e-$RUN.status"
say() { echo "[DEBUG] $* $(date +%T)" | tee -a "$S"; }
export SEMIO_DEV_STALE_COMPONENT_POLICY=serve
export PLAYWRIGHT_BROWSERS_PATH="$PWD/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright"
SHA=$(repo tools exec --light bun -- -e'console.log((await Bun.file(".cache/b/p/m/browser/prototype/modules/🖍️draw/🧾️receipt.json").json()).wasmSha256)')
say serving "$URL" sha "$SHA"
J() { name="$1"; shift; repo capacity run --memory=1500 --cpu=1 -- "$@" > "$G/e2e-$RUN-$name.log" 2>&1; say "$name exit $?"; }
for L in en de; do
  J "layers-$L" repo tools exec --light bun -- "$T/journey-layers-arrange-28.mjs" --serve "$URL" --locale "$L" --output "$G/e2e-$RUN-layers-$L"
  J "tools-$L" repo tools exec --light bun -- "$T/journey-tools-keyboard-28.mjs" "$L" "${URL}?plugin=draw"
  J "io-$L" repo tools exec --light bun -- "$T/journey-io-viewer-28.mjs" "$URL" "$L" "$G/e2e-$RUN-io-$L"
done
J attest repo tools exec --light bun -- "$T/attest-draw-journeys-26.ts" "j$RUN" "$SHA" "$URL" run
J viewer repo tools exec --light bun -- "$T/attest-draw-journeys-26.ts" "v$RUN" "$SHA" "$URL" viewer
J matrix sh "$T/blank-switch-matrix.sh" "$RUN" "artifact,select,inspection,catalogue,artifact2" 0 8 "$URL"
say done
