#!/bin/sh
# 🌙️ Gentle night job: ONE build attempt per quarter hour, only while the host is calm (3 GB spare, nothing waiting), at most 3 attempts per hour, stops at the first staged component. Never touches the shared services and never retries inside an attempt.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
G="$T/🗑️generated"
R="$G/gentle-night.txt"
DRIVER="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts"
MANIFEST="🌎️hub/🧩️compositions/🖍️draw/🧩️component/📦️packages/🦀️rust/Cargo.toml"
log() { echo "$*" >> "$R"; }
calm() {
  line=$(repo capacity status 2>/dev/null | head -1)
  spare=$(echo "$line" | sed -n 's/.*(floor [0-9]* MB, \(-\{0,1\}[0-9]*\) MB spare).*/\1/p')
  waiting=$(echo "$line" | sed -n 's/.*, \([0-9]*\) waiting.*/\1/p')
  [ -n "$spare" ] && [ "$spare" -ge 3000 ] && [ "${waiting:-1}" = 0 ]
}
log "gentle start $(date +%T)"
hour_start=$(date +%s); in_hour=0
for n in $(seq 1 40); do
  now=$(date +%s)
  if [ $((now - hour_start)) -ge 3600 ]; then hour_start=$now; in_hour=0; fi
  while [ "$in_hour" -ge 3 ]; do sleep 60; now=$(date +%s); [ $((now - hour_start)) -ge 3600 ] && { hour_start=$now; in_hour=0; }; done
  until calm; do sleep 60; done
  run="s29q$n"; in_hour=$((in_hour+1)); log "$run start $(date +%T)"
  SEMIO_OFFLOAD=never DRAW_NATIVE_BUILD_MODE=prototype repo tools exec --light bun -- "$T/draw-native-dev.ts" "$G" "component-r1-$run" "$DRIVER" component --manifest "$MANIFEST" > "$G/retry-r1-$run.out" 2>&1
  built=$(grep -ac "built, described and materialized" "$G/draw-native-component-r1-$run.log" 2>/dev/null)
  if [ "$built" -gt 0 ]; then
    log "$run built $(date +%T)"
    sh "$T/draw-stage-26.sh" "$run" >> "$G/final-$run-stage.log" 2>&1
    if grep -aq "stale" "$G/draw-native-prepare-$run.log" 2>/dev/null; then
      log "$run STALE"
      repo tools exec --light bun -- "$T/stale-list-29.ts" ".cache/b/p/m/browser/prototype/modules/🖍️draw" 2>&1 | grep '"path"' | sed 's/.*"path": "//;s/",*$//;s|🧰️framework/||' | sed 's/^/  stale: /' >> "$R"
    else
      M=".cache/b/p/m/browser/prototype/modules/🖍️draw"
      log "$run STAGED core=$(shasum -a 256 "$M/semio_hub_draw_component.core.wasm" | cut -d' ' -f1) json=$(shasum -a 256 "$M/🔣️.json" | cut -d' ' -f1)"
      exit 0
    fi
  else
    err=$(grep -aoE "killed by SIGTERM|graph service[^\"]{0,80}|Cargo artifact build failed|error(\[E[0-9]+\])?: [^\"]{0,120}" "$G/draw-native-component-r1-$run.log" 2>/dev/null | sort | uniq -c | sort -rn | head -2 | tr '\n' ';')
    log "$run FAILED ${err:-unknown} $(date +%T)"
  fi
  sleep 900
done
log "gentle done $(date +%T)"
