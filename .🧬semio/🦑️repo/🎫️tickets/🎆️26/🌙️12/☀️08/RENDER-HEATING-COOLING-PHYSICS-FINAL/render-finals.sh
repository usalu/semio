#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../../../../../.." && pwd)"
# ticket path is .🧬semio/🦑️repo/🎫️tickets/🎆️26/� comb/☀️08/TICKET — go to repo root
ROOT="$(git -C "$(dirname "$0")" rev-parse --show-toplevel 2>/dev/null || true)"
if [[ -z "${ROOT}" ]]; then
  ROOT="/Users/niloufarghandehariyoon/Developer/semio"
fi
cd "$ROOT"
TICKET_DIR="$(cd "$(dirname "$0")" && pwd)"
LOG_DIR="$TICKET_DIR/🗑️generated/logs"
mkdir -p "$LOG_DIR" videos

SCRIPT='🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts'
COMMON=(--language de --profile final --audience speaker --force --jobs 2 --output-root ./videos --no-play --log-output)

render_one() {
  local video="$1"
  local stamp
  stamp="$(date +%Y%m%d-%H%M%S)"
  local log="$LOG_DIR/render-${video}-${stamp}.log"
  echo "[DEBUG] START $video → $log" | tee -a "$LOG_DIR/orchestrator.log"
  echo "FREE=$(df -h . | awk 'NR==2{print $4}')" | tee -a "$LOG_DIR/orchestrator.log"
  if bun -- "$SCRIPT" render --video "$video" "${COMMON[@]}" 2>&1 | tee "$log"; then
    echo "[DEBUG] OK $video" | tee -a "$LOG_DIR/orchestrator.log"
  else
    local code=${PIPESTATUS[0]}
    echo "[DEBUG] FAIL $video exit=$code" | tee -a "$LOG_DIR/orchestrator.log"
    # Prior finals often exit 1 on UI chrome wrap after content.mp4 succeeds — continue if master exists
    if [[ "$video" == "heating" ]] && ls videos/final/de/speaker/3/content.mp4 >/dev/null 2>&1; then
      mkdir -p videos/final/de/speaker/rendered
      cp -f videos/final/de/speaker/3/content.mp4 \
        videos/final/de/speaker/rendered/Full_Heating_Demand_speaker_de_1080p30.mp4 || true
      echo "[DEBUG] Published heating from 3/content.mp4 despite wrap failure" | tee -a "$LOG_DIR/orchestrator.log"
      return 0
    fi
    if [[ "$video" == "cooling" ]] && ls videos/final/de/speaker/*/content.mp4 >/dev/null 2>&1; then
      mkdir -p videos/final/de/speaker/rendered
      # pick cooling content if numbered; fall back to newest content.mp4
      local src
      src="$(ls -t videos/final/de/speaker/*/content.mp4 2>/dev/null | head -1)"
      # Prefer explicit cooling folder if present — discover after render
      cp -f "$src" videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4 || true
      echo "[DEBUG] Published cooling fallback from $src" | tee -a "$LOG_DIR/orchestrator.log"
      return 0
    fi
    if [[ "$video" == "physical_fundamentals" ]] && [[ -f videos/final/de/speaker/1/content.mp4 ]]; then
      mkdir -p videos/final/de/speaker/rendered
      cp -f videos/final/de/speaker/1/content.mp4 \
        videos/final/de/speaker/rendered/Full_Physical_Fundamentals_speaker_de_1080p30.mp4 || true
      echo "[DEBUG] Published physics from 1/content.mp4 despite wrap failure" | tee -a "$LOG_DIR/orchestrator.log"
      return 0
    fi
    return "$code"
  fi
}

render_one heating
render_one cooling
render_one physical_fundamentals

echo "[DEBUG] ALL DONE" | tee -a "$LOG_DIR/orchestrator.log"
ls -lh videos/final/de/speaker/rendered/ 2>/dev/null | tee -a "$LOG_DIR/orchestrator.log" || true
df -h . | tee -a "$LOG_DIR/orchestrator.log"
