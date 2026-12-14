#!/usr/bin/env bash
set +e
cd /Users/niloufarghandehariyoon/Developer/semio
TICKET=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/FREEZE-COOLING-OUTDOOR-PERSON"
LOG="$TICKET/🗑️generated"
SCRIPT="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts"
COMMON=(--language de --profile final --audience speaker --jobs 1 --output-root ./videos --no-play --log-output)
mkdir -p "$LOG" "$LOG/ffmpeg"
log() { echo "[DEBUG] $*" | tee -a "$LOG/orchestrate-02.log"; }
MASTER="videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4"
CH="videos/final/de/speaker/4/v/Cooling_02_InternalGains.mp4"
BEFORE=$(stat -f '%m' "$CH" 2>/dev/null || echo 0)
log "BEGIN $(date -Iseconds) ch02_before=$BEFORE"
bun -- "$SCRIPT" render --video cooling --chapter Cooling_02_InternalGains "${COMMON[@]}" 2>&1 | tee "$LOG/render-cooling-02.log"
log "render exit=${PIPESTATUS[0]}"
AFTER=$(stat -f '%m' "$CH" 2>/dev/null || echo 0)
log "ch02_after=$AFTER"
LIST="$LOG/ffmpeg/cooling-chapters.txt"
: > "$LIST"
for c in Cooling_01_HeatingVsCooling Cooling_02_InternalGains Cooling_03_TransmissionHumidity \
         Cooling_04_SolarRadiation Cooling_05_Systemauslegung Cooling_06_Sommerstrategie; do
  clip="videos/final/de/speaker/4/v/${c}.mp4"
  [[ -f "$clip" ]] && echo "file '$(pwd)/${clip}'" >> "$LIST" || log "MISSING $clip"
done
n=$(wc -l < "$LIST" | tr -d ' ')
if [[ "$n" -eq 6 && "$AFTER" -gt "$BEFORE" ]]; then
  ffmpeg -y -f concat -safe 0 -i "$LIST" -c copy "$LOG/ffmpeg/cooling-content.mp4" 2>"$LOG/ffmpeg/cooling-02.err"
  cp -f "$LOG/ffmpeg/cooling-content.mp4" videos/final/de/speaker/4/content.mp4
  cp -f "$LOG/ffmpeg/cooling-content.mp4" "$MASTER"
  ls -lh "$MASTER" | tee -a "$LOG/orchestrate-02.log"
  log "PUBLISHED"
else
  log "SKIP n=$n after=$AFTER before=$BEFORE"
fi
log "ALL DONE $(date -Iseconds)"
