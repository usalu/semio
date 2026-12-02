#!/bin/sh
# 🔁️ After the g30 journeys finish, reruns the attestation and viewer journeys against the same served Draw build.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"; G="$T/🗑️generated"; S="$G/e2e-g30.status"; URL="$1"
until grep -q "done" "$S"; do sleep 20; done
export PLAYWRIGHT_BROWSERS_PATH="$PWD/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright"
SHA=$(repo tools exec --light bun -- -e'console.log((await Bun.file(".cache/b/p/m/browser/prototype/modules/🖍️draw/🧾️receipt.json").json()).wasmSha256)')
for mode in run viewer; do repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- "$T/attest-draw-journeys-26.ts" "r30$mode" "$SHA" "$URL" "$mode" > "$G/e2e-g30-attest2-$mode.log" 2>&1; echo "[DEBUG] attest2-$mode exit $? $(date +%T)" >> "$S"; done
