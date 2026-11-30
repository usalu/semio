#!/bin/sh
# 🧪️ Waits for the s29g component build, stages it, records the staged hashes and stops; no server is started and no identity is overridden.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
G="$T/🗑️generated"
RUN="${1:-s29g}"
S="$G/final-$RUN.status"
say() { echo "[DEBUG] $* $(date +%T)" | tee -a "$S"; }
until grep -q "built round" "$G/wait-$RUN.status" 2>/dev/null; do sleep 15; done
say built
sh "$T/draw-stage-26.sh" "$RUN" >> "$G/final-$RUN-stage.log" 2>&1 || { say stage failed; exit 1; }
say staged
M=".cache/b/p/m/browser/prototype/modules/🖍️draw"
say staged-core "$(shasum -a 256 "$M/semio_hub_draw_component.core.wasm" | cut -d' ' -f1)" staged-json "$(shasum -a 256 "$M/🔣️.json" | cut -d' ' -f1)"
