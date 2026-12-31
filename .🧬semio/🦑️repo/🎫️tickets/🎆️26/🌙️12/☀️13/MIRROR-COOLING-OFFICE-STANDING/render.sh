#!/usr/bin/env bash
set +e
cd /Users/niloufarghandehariyoon/Developer/semio
TICKET=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/MIRROR-COOLING-OFFICE-STANDING"
LOG="$TICKET/🗑️generated"
SCRIPT="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts"
mkdir -p "$LOG" "$LOG/ffmpeg" videos/final/de/speaker/rendered
log() { echo "[DEBUG] $*" | tee -a "$LOG/orchestrate.log"; }

CH_BEFORE=$(stat -f '%m' videos/final/de/speaker/4/v/Cooling_02_InternalGains.mp4 2>/dev/null || echo 0)
log "BEGIN $(date -Iseconds) chapter_before=$CH_BEFORE"
bun -- "$SCRIPT" render --video cooling --chapter Cooling_02_InternalGains \
  --language de --profile final --audience speaker \
  --jobs 1 --output-root ./videos --no-play --log-output \
  2>&1 | tee "$LOG/render-cooling02.log"
log "render exit=${PIPESTATUS[0]}"
CH_AFTER=$(stat -f '%m' videos/final/de/speaker/4/v/Cooling_02_InternalGains.mp4 2>/dev/null || echo 0)
log "chapter_after=$CH_AFTER"

LIST="$LOG/ffmpeg/cooling-chapters.txt"
: > "$LIST"
for c in Cooling_01_HeatingVsCooling Cooling_02_InternalGains Cooling_03_TransmissionHumidity \
         Cooling_04_SolarRadiation Cooling_05_Systemauslegung Cooling_06_Sommerstrategie; do
  clip="videos/final/de/speaker/4/v/${c}.mp4"
  [[ -f "$clip" ]] && echo "file '$(pwd)/${clip}'" >> "$LIST" || log "MISSING $clip"
done
n=$(wc -l < "$LIST" | tr -d ' ')
if [[ "$n" -eq 6 && "$CH_AFTER" -gt "$CH_BEFORE" ]]; then
  ffmpeg -y -f concat -safe 0 -i "$LIST" -c copy "$LOG/ffmpeg/cooling-content.mp4" 2>"$LOG/ffmpeg/cooling.err"
  cp -f "$LOG/ffmpeg/cooling-content.mp4" videos/final/de/speaker/4/content.mp4
  cp -f "$LOG/ffmpeg/cooling-content.mp4" videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4
  ls -lh videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4 | tee -a "$LOG/orchestrate.log"
  log "PUBLISHED"
else
  log "SKIP publish n=$n after=$CH_AFTER before=$CH_BEFORE"
fi
log "ALL DONE $(date -Iseconds)"
