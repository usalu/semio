#!/bin/sh
# 🌙️ Patient night job: adopts the running s29h round, then up to eleven more build+stage rounds from current sources; stops at the first staged round; records start/end, result, captured emitter error and stale files per round. Edits no sources.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
G="$T/🗑️generated"
R="$G/rounds-night.txt"
log() { echo "$*" >> "$R"; }
stale() { repo tools exec --light bun -- "$T/stale-list-29.ts" ".cache/b/p/m/browser/prototype/modules/🖍️draw" 2>&1 | grep '"path"' | sed 's/.*"path": "//;s/",*$//' | sed 's|🧰️framework/||' | while read -r p; do echo "  stale: $p"; done >> "$R"; }
verdict() {
  run="$1"; st="$G/final-$run.status"
  if grep -aq "staged-core" "$st" 2>/dev/null; then log "$run STAGED $(grep -a staged-core "$st" | tail -1)"; return 0; fi
  if grep -aq "stage failed" "$st" 2>/dev/null; then log "$run STALE"; stale; return 1; fi
  log "$run BUILD-FAILED: capturing the emitter build error"
  repo capacity run --memory=3500 --cpu=2 --jobs=1 -- repo run @semio-tech/os-plugin-describe-rs:build > "$G/emitter-$run.log" 2>&1
  grep -aE "error(\[E[0-9]+\])?:|could not compile|SIGTERM|cancelled" "$G/emitter-$run.log" | head -6 | cut -c1-300 | sed 's/^/  emitter: /' >> "$R"
  return 1
}
log "night start $(date +%T)"
while kill -0 40191 2>/dev/null; do sleep 30; done
log "s29h end $(date +%T)"
verdict s29h && { log "night done $(date +%T) staged s29h"; exit 0; }
for n in 1 2 3 4 5 6 7 8 9 10 11; do
  run="s29n$n"; log "$run start $(date +%T)"
  sh "$T/round-29i.sh" "$run" > "$G/round-$run.out" 2>&1
  log "$run end $(date +%T)"
  verdict "$run" && { log "night done $(date +%T) staged $run"; exit 0; }
done
log "night done $(date +%T) no staged round"
