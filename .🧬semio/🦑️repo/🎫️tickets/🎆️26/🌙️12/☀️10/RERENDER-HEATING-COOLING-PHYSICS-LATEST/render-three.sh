#!/usr/bin/env bash
set +e
cd /Users/niloufarghandehariyoon/Developer/semio
TICKET=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/RERENDER-HEATING-COOLING-PHYSICS-LATEST"
LOG="$TICKET/🗑️generated"
SCRIPT="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts"
COMMON=(--language de --profile final --audience speaker --force --jobs 1 --output-root ./videos --no-play --log-output)
mkdir -p "$LOG" videos/final/de/speaker/rendered
log() { echo "[DEBUG] $*" | tee -a "$LOG/orchestrate.log"; }
publish() {
  local lesson="$1" master="$2"
  if [[ -f "videos/final/de/speaker/$lesson/content.mp4" ]]; then
    cp -f "videos/final/de/speaker/$lesson/content.mp4" "videos/final/de/speaker/rendered/$master"
    ls -lh "videos/final/de/speaker/rendered/$master" | tee -a "$LOG/orchestrate.log"
  else
    log "MISSING lesson $lesson for $master"
  fi
}

log "BEGIN $(date -Iseconds) free=$(df -h . | awk 'NR==2{print $4}')"

log "START heating"
bun -- "$SCRIPT" render --video heating "${COMMON[@]}" 2>&1 | tee "$LOG/heating.log"
log "heating exit=$?"
bun -- "$SCRIPT" render --video heating --language de --profile final --audience speaker --concat-only --output-root ./videos --no-play 2>&1 | tee "$LOG/concat-heating.log"
publish 3 Full_Heating_Demand_speaker_de_1080p30.mp4

log "START cooling"
bun -- "$SCRIPT" render --video cooling "${COMMON[@]}" 2>&1 | tee "$LOG/cooling.log"
log "cooling exit=$?"
bun -- "$SCRIPT" render --video cooling --language de --profile final --audience speaker --concat-only --output-root ./videos --no-play 2>&1 | tee "$LOG/concat-cooling.log"
publish 4 Full_Cooling_speaker_de_1080p30.mp4

log "START physical_fundamentals"
bun -- "$SCRIPT" render --video physical_fundamentals "${COMMON[@]}" 2>&1 | tee "$LOG/physics.log"
log "physics exit=$?"
bun -- "$SCRIPT" render --video physical_fundamentals --language de --profile final --audience speaker --concat-only --output-root ./videos --no-play 2>&1 | tee "$LOG/concat-physics.log"
publish 1 Full_Physical_Fundamentals_speaker_de_1080p30.mp4

log "ALL DONE $(date -Iseconds)"
ls -lh videos/final/de/speaker/rendered/Full_{Heating_Demand,Cooling,Physical_Fundamentals}_speaker_de_1080p30.mp4 | tee -a "$LOG/orchestrate.log"
