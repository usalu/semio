#!/usr/bin/env bash
set +e
cd /Users/niloufarghandehariyoon/Developer/semio
TICKET=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/RERENDER-HEATING-COOLING-PHYSICS-LATEST"
LOG="$TICKET/🗑️generated"
SCRIPT="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts"
COMMON=(--language de --profile final --audience speaker --force --jobs 1 --output-root ./videos --no-play --log-output)
log() { echo "[DEBUG] $*" | tee -a "$LOG/orchestrate.log"; }

concat_publish() {
  local video="$1" lesson="$2" master="$3"
  log "CONCAT ${video}"
  bun -- "$SCRIPT" render --video "$video" --language de --profile final --audience speaker \
    --concat-only --output-root ./videos --no-play 2>&1 | tee "$LOG/concat-${video}.log"
  if [[ -f "videos/final/de/speaker/${lesson}/content.mp4" ]]; then
    cp -f "videos/final/de/speaker/${lesson}/content.mp4" "videos/final/de/speaker/rendered/${master}"
    ls -lh "videos/final/de/speaker/rendered/${master}" | tee -a "$LOG/orchestrate.log"
  else
    log "MISSING content for lesson ${lesson}"
  fi
}

log "CONTINUE $(date -Iseconds) free=$(df -h . | awk 'NR==2{print $4}')"
log "Heating_04 already complete; render Heating_01"

bun -- "$SCRIPT" render --video heating --chapter Heating_01_Introduction "${COMMON[@]}" 2>&1 | tee "$LOG/render-heating01.log"
log "heating01 exit=${PIPESTATUS[0]}"
concat_publish heating 3 Full_Heating_Demand_speaker_de_1080p30.mp4

log "START cooling chapters"
bun -- "$SCRIPT" render --video cooling --chapter Cooling_02_InternalGains --chapter Cooling_03_TransmissionHumidity "${COMMON[@]}" 2>&1 | tee "$LOG/render-cooling.log"
log "cooling exit=${PIPESTATUS[0]}"
concat_publish cooling 4 Full_Cooling_speaker_de_1080p30.mp4

log "START physics"
bun -- "$SCRIPT" render --video physical_fundamentals --chapter PhysicalFundamentals_FullSection "${COMMON[@]}" 2>&1 | tee "$LOG/render-physics.log"
log "physics exit=${PIPESTATUS[0]}"
concat_publish physical_fundamentals 1 Full_Physical_Fundamentals_speaker_de_1080p30.mp4

log "ALL DONE $(date -Iseconds)"
ls -lh videos/final/de/speaker/rendered/Full_{Heating_Demand,Cooling,Physical_Fundamentals}_speaker_de_1080p30.mp4 | tee -a "$LOG/orchestrate.log"
