#!/usr/bin/env bash
# Force-rerender fixed chapters into final DE speaker masters.
set -euo pipefail
ROOT="/Users/niloufarghandehariyoon/Developer/semio"
cd "$ROOT"
TICKET=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️09/RERENDER-FIXED-ENERGY-FINALS"
LOG_DIR="$TICKET/🗑️generated"
SCRIPT="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts"
mkdir -p "$LOG_DIR" videos/final/de/speaker/rendered
ORCH="$LOG_DIR/orchestrate.log"
COMMON=(--language de --profile final --audience speaker --force --jobs 2 --output-root ./videos --no-play --log-output)

log() { echo "[DEBUG] $*" | tee -a "$ORCH"; }

render_chapters() {
  local video="$1"; shift
  local stamp log
  stamp="$(date +%Y%m%d-%H%M%S)"
  log="render-${video}-${stamp}.log"
  log "START ${video} chapters=$* free=$(df -h . | awk 'NR==2{print $4}')"
  local chap_args=()
  local c
  for c in "$@"; do
    chap_args+=(--chapter "$c")
  done
  bun -- "$SCRIPT" render --video "$video" "${chap_args[@]}" "${COMMON[@]}" 2>&1 | tee "$LOG_DIR/$log"
  local ec=${PIPESTATUS[0]}
  log "DONE ${video} chapters exit=${ec}"
  return "$ec"
}

concat_and_publish() {
  local video="$1" lesson="$2" master="$3"
  log "CONCAT ${video}"
  bun -- "$SCRIPT" render --video "$video" --language de --profile final --audience speaker \
    --concat-only --output-root ./videos --no-play 2>&1 | tee -a "$LOG_DIR/concat-${video}.log" || true
  if [[ -f "videos/final/de/speaker/${lesson}/content.mp4" ]]; then
    cp -f "videos/final/de/speaker/${lesson}/content.mp4" "videos/final/de/speaker/rendered/${master}"
    ls -lh "videos/final/de/speaker/rendered/${master}" | tee -a "$ORCH"
  else
    log "MISSING content for lesson ${lesson} (${video})"
  fi
}

log "BEGIN $(date -Iseconds)"

# Heating: Wärmebrücken + internal-gains formula clearance
render_chapters heating Heating_02_Conduction Heating_04_InternalGains
concat_and_publish heating 3 Full_Heating_Demand_speaker_de_1080p30.mp4

# Cooling: office desk/laptop/shades + thermal-mass summer excerpt
render_chapters cooling Cooling_02_InternalGains Cooling_03_TransmissionHumidity
# lesson index for cooling may be 4 or 5 — prefer content next to Cooling chapter tree
if [[ -f videos/final/de/speaker/4/content.mp4 ]]; then
  concat_and_publish cooling 4 Full_Cooling_speaker_de_1080p30.mp4
elif [[ -f videos/final/de/speaker/5/content.mp4 ]]; then
  concat_and_publish cooling 5 Full_Cooling_speaker_de_1080p30.mp4
else
  bun -- "$SCRIPT" render --video cooling --language de --profile final --audience speaker \
    --concat-only --output-root ./videos --no-play 2>&1 | tee -a "$LOG_DIR/concat-cooling.log" || true
  src="$(find videos/final/de/speaker -name content.mp4 -path '*/speaker/*/content.mp4' | head -1)"
  [[ -n "${src:-}" ]] && cp -f "$src" videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4
fi

# Physics: thermal-mass summer + Detail A (full section)
render_chapters physical_fundamentals PhysicalFundamentals_FullSection
concat_and_publish physical_fundamentals 1 Full_Physical_Fundamentals_speaker_de_1080p30.mp4

log "END $(date -Iseconds)"
ls -lh videos/final/de/speaker/rendered/Full_{Heating_Demand,Cooling,Physical_Fundamentals}_speaker_de_1080p30.mp4 | tee -a "$ORCH"
