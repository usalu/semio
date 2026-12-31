#!/usr/bin/env bash
set +e
cd /Users/niloufarghandehariyoon/Developer/semio
TICKET=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/RERENDER-COOLING-NEWEST-REUSE"
LOG="$TICKET/🗑️generated"
SCRIPT="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts"
COMMON=(--language de --profile final --audience speaker --jobs 1 --output-root ./videos --no-play --log-output)
mkdir -p "$LOG" "$LOG/ffmpeg" videos/final/de/speaker/rendered
log() { echo "[DEBUG] $*" | tee -a "$LOG/orchestrate.log"; }

log "BEGIN $(date -Iseconds) free=$(df -h . | awk 'NR==2{print $4}')"
log "START cooling stale chapters (no --force); reuse Cooling_05"

bun -- "$SCRIPT" render --video cooling \
  --chapter Cooling_01_HeatingVsCooling \
  --chapter Cooling_02_InternalGains \
  --chapter Cooling_03_TransmissionHumidity \
  --chapter Cooling_04_SolarRadiation \
  --chapter Cooling_06_Sommerstrategie \
  "${COMMON[@]}" 2>&1 | tee "$LOG/render-cooling.log"
log "render exit=${PIPESTATUS[0]}"

LIST="$LOG/ffmpeg/cooling-chapters.txt"
: > "$LIST"
for c in Cooling_01_HeatingVsCooling Cooling_02_InternalGains Cooling_03_TransmissionHumidity \
         Cooling_04_SolarRadiation Cooling_05_Systemauslegung Cooling_06_Sommerstrategie; do
  clip="videos/final/de/speaker/4/v/${c}.mp4"
  if [[ -f "$clip" ]]; then
    echo "file '$(pwd)/${clip}'" >> "$LIST"
  else
    log "MISSING $clip"
  fi
done
n=$(wc -l < "$LIST" | tr -d ' ')
if [[ "$n" -eq 6 ]]; then
  ffmpeg -y -f concat -safe 0 -i "$LIST" -c copy "$LOG/ffmpeg/cooling-content.mp4" 2>"$LOG/ffmpeg/cooling-ffmpeg.err"
  cp -f "$LOG/ffmpeg/cooling-content.mp4" videos/final/de/speaker/4/content.mp4
  cp -f "$LOG/ffmpeg/cooling-content.mp4" videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4
  ls -lh videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4 | tee -a "$LOG/orchestrate.log"
  stat -f '%Sm' -t '%Y-%m-%d %H:%M' videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4 | tee -a "$LOG/orchestrate.log"
  log "PUBLISHED"
else
  log "SKIP publish have=$n"
fi
log "ALL DONE $(date -Iseconds)"
