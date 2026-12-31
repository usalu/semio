#!/usr/bin/env bash
set +e
cd /Users/niloufarghandehariyoon/Developer/semio
TICKET=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/REMOVE-HEATING-BEAT9-WALL-OVERLAY"
LOG="$TICKET/🗑️generated"
SCRIPT="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts"
COMMON=(--language de --profile final --audience speaker --jobs 1 --output-root ./videos --no-play --log-output)
mkdir -p "$LOG" "$LOG/ffmpeg" videos/final/de/speaker/rendered
log() { echo "[DEBUG] $*" | tee -a "$LOG/orchestrate.log"; }

MASTER="videos/final/de/speaker/rendered/Full_Heating_Demand_speaker_de_1080p30.mp4"
BEFORE=$(stat -f '%m' "$MASTER" 2>/dev/null || echo 0)
CH01="videos/final/de/speaker/3/v/Heating_01_Introduction.mp4"
CH01_BEFORE=$(stat -f '%m' "$CH01" 2>/dev/null || echo 0)
log "BEGIN $(date -Iseconds) master_before=$BEFORE ch01_before=$CH01_BEFORE"
log "START Heating_01_Introduction (no --force)"

bun -- "$SCRIPT" render --video heating --chapter Heating_01_Introduction \
  "${COMMON[@]}" 2>&1 | tee "$LOG/render-heating-01.log"
log "render exit=${PIPESTATUS[0]}"

LIST="$LOG/ffmpeg/heating-chapters.txt"
: > "$LIST"
for c in Heating_01_Introduction \
         Heating_02_Conduction \
         Heating_03_Convection \
         Heating_04_InternalGains \
         Heating_05_Solar \
         Heating_06_FinalCalculation; do
  clip="videos/final/de/speaker/3/v/${c}.mp4"
  if [[ -f "$clip" ]]; then
    echo "file '$(pwd)/${clip}'" >> "$LIST"
  else
    log "MISSING $clip"
  fi
done
n=$(wc -l < "$LIST" | tr -d ' ')
ch01_after=$(stat -f '%m' "$CH01" 2>/dev/null || echo 0)
log "chapters=$n ch01_after=$ch01_after"
if [[ "$n" -eq 6 && "$ch01_after" -gt "$CH01_BEFORE" ]]; then
  ffmpeg -y -f concat -safe 0 -i "$LIST" -c copy "$LOG/ffmpeg/heating-content.mp4" 2>"$LOG/ffmpeg/heating.err"
  mkdir -p videos/final/de/speaker/3
  cp -f "$LOG/ffmpeg/heating-content.mp4" videos/final/de/speaker/3/content.mp4
  cp -f "$LOG/ffmpeg/heating-content.mp4" "$MASTER"
  ls -lh "$MASTER" | tee -a "$LOG/orchestrate.log"
  stat -f '%Sm' -t '%Y-%m-%d %H:%M' "$MASTER" | tee -a "$LOG/orchestrate.log"
  log "PUBLISHED"
else
  log "SKIP publish n=$n ch01_after=$ch01_after ch01_before=$CH01_BEFORE"
fi
log "ALL DONE $(date -Iseconds)"
