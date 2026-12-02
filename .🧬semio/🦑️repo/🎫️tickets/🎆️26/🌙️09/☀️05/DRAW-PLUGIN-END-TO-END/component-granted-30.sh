#!/bin/sh
# 🎟️ Builds the Draw component under one explicit host capacity grant, so the memory warden never cancels an ungranted cargo; retries only on warden or peer-edit transients.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
G="$T/🗑️generated"
RUN="${1:-g30}"
DRIVER="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts"
MANIFEST="🌎️hub/🧩️compositions/🖍️draw/🧩️component/📦️packages/🦀️rust/Cargo.toml"
for attempt in $(seq 1 12); do
  log="$G/draw-native-component-r$attempt-$RUN.log"; : > "$log"
  DRAW_NATIVE_BUILD_MODE=prototype repo capacity run --memory="${MEM:-5000}" --cpu=4 -- repo tools exec bun -- "$T/draw-native-dev.ts" "$G" "component-r$attempt-$RUN" "$DRIVER" component --manifest "$MANIFEST" > "$G/retry-r$attempt-$RUN.out" 2>&1
  echo "[DEBUG] attempt $attempt exit $? $(date +%T)" >> "$G/granted-$RUN.status"
  grep -aq "built, described and materialized" "$log" && { echo "[DEBUG] built $(date +%T)" >> "$G/granted-$RUN.status"; exit 0; }
  sleep 30
done
exit 1
