#!/usr/bin/env bash
set -uo pipefail
cd /Users/niloufarghandehariyoon/Developer/semio
TICKET="/Users/niloufarghandehariyoon/Developer/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/RENDER-HEATING-COOLING-PHYSICS-FINAL"
LOG_DIR="$TICKET/🗑️generated/logs"
mkdir -p "$LOG_DIR"
ORCH="$LOG_DIR/orchestrator.log"
SCRIPT='🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts'
COMMON=(--language de --profile final --audience speaker --force --jobs 2 --output-root ./videos --no-play --log-output)

echo "[DEBUG] Waiting for heating shell PID 6102" | tee -a "$ORCH"
while kill -0 6102 2>/dev/null; do sleep 30; done
echo "[DEBUG] Heating shell ended at $(date -Iseconds)" | tee -a "$ORCH"

# Publish heating master if content exists
mkdir -p videos/final/de/speaker/rendered
if [[ -f videos/final/de/speaker/3/content.mp4 ]]; then
  cp -f videos/final/de/speaker/3/content.mp4 videos/final/de/speaker/rendered/Full_Heating_Demand_speaker_de_1080p30.mp4
  echo "[DEBUG] Published heating master" | tee -a "$ORCH"
  ls -lh videos/final/de/speaker/rendered/Full_Heating_Demand_speaker_de_1080p30.mp4 | tee -a "$ORCH"
fi

render_one() {
  local video="$1"
  local stamp; stamp="$(date +%Y%m%d-%H%M%S)"
  local log="$LOG_DIR/render-${video}-${stamp}.log"
  echo "[DEBUG] START $video → $log FREE=$(df -h . | awk 'NR==2{print $4}')" | tee -a "$ORCH"
  set +e
  bun -- "$SCRIPT" render --video "$video" "${COMMON[@]}" 2>&1 | tee "$log"
  local code=${PIPESTATUS[0]}
  set -e
  echo "[DEBUG] END $video exit=$code" | tee -a "$ORCH"
  return 0
}

render_one cooling
# publish cooling: prefer newest chapter tree content after cooling render
if [[ -f videos/final/de/speaker/4/content.mp4 ]]; then
  cp -f videos/final/de/speaker/4/content.mp4 videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4
elif [[ -f videos/final/de/speaker/5/content.mp4 ]]; then
  cp -f videos/final/de/speaker/5/content.mp4 videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4
else
  src=$(ls -t videos/final/de/speaker/*/content.mp4 2>/dev/null | head -1 || true)
  [[ -n "$src" ]] && cp -f "$src" videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4
fi
[[ -f videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4 ]] && ls -lh videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4 | tee -a "$ORCH"

render_one physical_fundamentals
if [[ -f videos/final/de/speaker/1/content.mp4 ]]; then
  cp -f videos/final/de/speaker/1/content.mp4 videos/final/de/speaker/rendered/Full_Physical_Fundamentals_speaker_de_1080p30.mp4
  ls -lh videos/final/de/speaker/rendered/Full_Physical_Fundamentals_speaker_de_1080p30.mp4 | tee -a "$ORCH"
fi

echo "[DEBUG] ALL DONE $(date -Iseconds)" | tee -a "$ORCH"
ls -lh videos/final/de/speaker/rendered/ | tee -a "$ORCH"
df -h . | tee -a "$ORCH"
