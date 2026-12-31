#!/usr/bin/env bash
set +e
cd /Users/niloufarghandehariyoon/Developer/semio
TICKET=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/RERENDER-HEATING-COOLING-PHYSICS-LATEST"
LOG="$TICKET/🗑️generated"
SCRIPT="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts"
COMMON=(--language de --profile final --audience speaker --force --jobs 1 --output-root ./videos --no-play --log-output)
mkdir -p "$LOG" videos/final/de/speaker/rendered
log() { echo "[DEBUG] $*" | tee -a "$LOG/orchestrate.log"; }

render_chapters() {
  local video="$1"; shift
  log "START ${video} chapters=$* free=$(df -h . | awk 'NR==2{print $4}')"
  local chap_args=()
  local c
  for c in "$@"; do chap_args+=(--chapter "$c"); done
  bun -- "$SCRIPT" render --video "$video" "${chap_args[@]}" "${COMMON[@]}" 2>&1 | tee "$LOG/render-${video}.log"
  log "DONE ${video} exit=${PIPESTATUS[0]}"
}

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

log "BEGIN selective $(date -Iseconds) free=$(df -h . | awk 'NR==2{print $4}')"
log "Skip Heating_02_Conduction (chapter already 2026-12-09 after ψ fix)"

render_chapters heating Heating_01_Introduction Heating_04_InternalGains
concat_publish heating 3 Full_Heating_Demand_speaker_de_1080p30.mp4

render_chapters cooling Cooling_02_InternalGains Cooling_03_TransmissionHumidity
concat_publish cooling 4 Full_Cooling_speaker_de_1080p30.mp4

render_chapters physical_fundamentals PhysicalFundamentals_FullSection
concat_publish physical_fundamentals 1 Full_Physical_Fundamentals_speaker_de_1080p30.mp4

log "ALL DONE $(date -Iseconds)"
ls -lh videos/final/de/speaker/rendered/Full_{Heating_Demand,Cooling,Physical_Fundamentals}_speaker_de_1080p30.mp4 | tee -a "$LOG/orchestrate.log"
