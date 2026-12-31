#!/usr/bin/env bash
set -uo pipefail
cd /Users/niloufarghandehariyoon/Developer/semio
TICKET="$(python3 - <<'PY'
from pathlib import Path
print(next(Path('/Users/niloufarghandehariyoon/Developer/semio').glob('.🧬semio/🦑️repo/🎫️tickets/🎆️26/*/☀️08/RENDER-HEATING-COOLING-PHYSICS-FINAL')))
PY
)"
LOG_DIR="$TICKET/🗑️generated/logs"
mkdir -p "$LOG_DIR" videos/final/de/speaker/rendered
ORCH="$LOG_DIR/orchestrator.log"
SCRIPT='🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts'
COMMON=(--language de --profile final --audience speaker --force --jobs 2 --output-root ./videos --no-play --log-output)

echo "[DEBUG] queue-rest waiting for heating to finish $(date -Iseconds)" | tee -a "$ORCH"
while pgrep -f '--video heating --profile final' >/dev/null 2>&1; do
  sleep 60
  echo "[DEBUG] heating still running $(date +%H:%M:%S) free=$(df -h . | awk 'NR==2{print $4}')" | tee -a "$ORCH"
done
echo "[DEBUG] heating finished $(date -Iseconds)" | tee -a "$ORCH"

if [[ -f videos/final/de/speaker/3/content.mp4 ]]; then
  cp -f videos/final/de/speaker/3/content.mp4 videos/final/de/speaker/rendered/Full_Heating_Demand_speaker_de_1080p30.mp4
  ls -lh videos/final/de/speaker/rendered/Full_Heating_Demand_speaker_de_1080p30.mp4 | tee -a "$ORCH"
fi

for video in cooling physical_fundamentals; do
  stamp=$(date +%Y%m%d-%H%M%S)
  log="$LOG_DIR/render-${video}-${stamp}.log"
  echo "[DEBUG] START $video → $log free=$(df -h . | awk 'NR==2{print $4}')" | tee -a "$ORCH"
  set +e
  bun -- "$SCRIPT" render --video "$video" "${COMMON[@]}" 2>&1 | tee "$log"
  code=${PIPESTATUS[0]}
  set -e
  echo "[DEBUG] END $video exit=$code $(date -Iseconds)" | tee -a "$ORCH"
done

[[ -f videos/final/de/speaker/4/content.mp4 ]] && cp -f videos/final/de/speaker/4/content.mp4 videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4
# cooling lesson number may vary — pick by inspecting chapter folders if needed
if [[ ! -f videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4 ]]; then
  # Prefer content next to cooling chapter markers
  for n in 4 5 2 3; do
    if [[ -f videos/final/de/speaker/$n/content.mp4 ]] && [[ $n -ne 3 ]] && [[ $n -ne 1 ]]; then
      cp -f "videos/final/de/speaker/$n/content.mp4" videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4
      break
    fi
  done
fi
[[ -f videos/final/de/speaker/1/content.mp4 ]] && cp -f videos/final/de/speaker/1/content.mp4 videos/final/de/speaker/rendered/Full_Physical_Fundamentals_speaker_de_1080p30.mp4

echo "[DEBUG] ALL DONE $(date -Iseconds)" | tee -a "$ORCH"
ls -lh videos/final/de/speaker/rendered/ | tee -a "$ORCH"
df -h . | tee -a "$ORCH"
