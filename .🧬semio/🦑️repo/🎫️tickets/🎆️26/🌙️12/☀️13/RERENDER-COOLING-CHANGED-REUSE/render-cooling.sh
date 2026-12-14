#!/usr/bin/env bash
set +e
cd /Users/niloufarghandehariyoon/Developer/semio
TICKET=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/RERENDER-COOLING-CHANGED-REUSE"
LOG="$TICKET/🗑️generated"
SCRIPT="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts"
COMMON=(--language de --profile final --audience speaker --jobs 1 --output-root ./videos --no-play --log-output)
mkdir -p "$LOG" "$LOG/ffmpeg" videos/final/de/speaker/rendered
log() { echo "[DEBUG] $*" | tee -a "$LOG/orchestrate.log"; }

MASTER="videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4"
BEFORE=$(stat -f '%m' "$MASTER" 2>/dev/null || echo 0)
log "BEGIN $(date -Iseconds) master_before=$BEFORE"

bun -- "$SCRIPT" render --video cooling \
  --chapter Cooling_01_HeatingVsCooling \
  --chapter Cooling_02_InternalGains \
  --chapter Cooling_03_TransmissionHumidity \
  --chapter Cooling_04_SolarRadiation \
  --chapter Cooling_05_Systemauslegung \
  --chapter Cooling_06_Sommerstrategie \
  "${COMMON[@]}" 2>&1 | tee "$LOG/render-cooling.log"
log "render exit=${PIPESTATUS[0]}"

LIST="$LOG/ffmpeg/cooling-chapters.txt"
: > "$LIST"
newest=0
for c in Cooling_01_HeatingVsCooling Cooling_02_InternalGains Cooling_03_TransmissionHumidity \
         Cooling_04_SolarRadiation Cooling_05_Systemauslegung Cooling_06_Sommerstrategie; do
  clip="videos/final/de/speaker/4/v/${c}.mp4"
  if [[ -f "$clip" ]]; then
    echo "file '$(pwd)/${clip}'" >> "$LIST"
    t=$(stat -f '%m' "$clip")
    (( t > newest )) && newest=$t
  else
    log "MISSING $clip"
  fi
done
n=$(wc -l < "$LIST" | tr -d ' ')
log "chapters=$n newest=$newest before=$BEFORE"
if [[ "$n" -eq 6 && "$newest" -gt "$BEFORE" ]]; then
  ffmpeg -y -f concat -safe 0 -i "$LIST" -c copy "$LOG/ffmpeg/cooling-content.mp4" 2>"$LOG/ffmpeg/cooling.err"
  mkdir -p videos/final/de/speaker/4
  cp -f "$LOG/ffmpeg/cooling-content.mp4" videos/final/de/speaker/4/content.mp4
  cp -f "$LOG/ffmpeg/cooling-content.mp4" "$MASTER"
  ls -lh "$MASTER" | tee -a "$LOG/orchestrate.log"
  stat -f '%Sm' -t '%Y-%m-%d %H:%M' "$MASTER" | tee -a "$LOG/orchestrate.log"
  log "PUBLISHED"
else
  log "SKIP publish n=$n newest=$newest before=$BEFORE"
fi
log "ALL DONE $(date -Iseconds)"
