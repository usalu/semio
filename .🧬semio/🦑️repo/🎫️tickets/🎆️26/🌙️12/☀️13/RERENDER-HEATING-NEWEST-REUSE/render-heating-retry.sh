#!/usr/bin/env bash
set +e
cd /Users/niloufarghandehariyoon/Developer/semio
TICKET=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/RERENDER-HEATING-NEWEST-REUSE"
LOG="$TICKET/🗑️generated"
SCRIPT="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts"
COMMON=(--language de --profile final --audience speaker --jobs 1 --output-root ./videos --no-play --log-output)
mkdir -p "$LOG" "$LOG/ffmpeg" videos/final/de/speaker/rendered
log() { echo "[DEBUG] $*" | tee -a "$LOG/orchestrate-retry.log"; }

MASTER="videos/final/de/speaker/rendered/Full_Heating_Demand_speaker_de_1080p30.mp4"
BEFORE=$(stat -f '%m' "$MASTER" 2>/dev/null || echo 0)
# also track chapter mtimes before
declare -A CH_BEFORE
for c in Heating_01_Introduction \
         Heating_02_Conduction \
         Heating_03_Convection \
         Heating_04_InternalGains \
         Heating_05_Solar \
         Heating_06_FinalCalculation; do
  clip="videos/final/de/speaker/3/v/${c}.mp4"
  CH_BEFORE[$c]=$(stat -f '%m' "$clip" 2>/dev/null || echo 0)
done
log "RETRY BEGIN $(date -Iseconds) master_before=$BEFORE free=$(df -h . | awk 'NR==2{print $4}')"

bun -- "$SCRIPT" render --video heating \
  --chapter Heating_01_Introduction \
  --chapter Heating_02_Conduction \
  --chapter Heating_03_Convection \
  --chapter Heating_04_InternalGains \
  --chapter Heating_05_Solar \
  --chapter Heating_06_FinalCalculation \
  "${COMMON[@]}" 2>&1 | tee "$LOG/render-heating-retry.log"
log "render exit=${PIPESTATUS[0]}"

updated=0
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
    t=$(stat -f '%m' "$clip")
    log "chapter $c mtime=$t before=${CH_BEFORE[$c]}"
    (( t > ${CH_BEFORE[$c]} )) && updated=$((updated+1))
  else
    log "MISSING $clip"
  fi
done
n=$(wc -l < "$LIST" | tr -d ' ')
if [[ "$n" -eq 6 && "$updated" -ge 1 ]]; then
  ffmpeg -y -f concat -safe 0 -i "$LIST" -c copy "$LOG/ffmpeg/heating-content.mp4" 2>"$LOG/ffmpeg/heating-retry.err"
  cp -f "$LOG/ffmpeg/heating-content.mp4" videos/final/de/speaker/3/content.mp4
  cp -f "$LOG/ffmpeg/heating-content.mp4" "$MASTER"
  ls -lh "$MASTER" | tee -a "$LOG/orchestrate-retry.log"
  stat -f '%Sm' -t '%Y-%m-%d %H:%M' "$MASTER" | tee -a "$LOG/orchestrate-retry.log"
  log "PUBLISHED updated_chapters=$updated"
else
  log "SKIP publish n=$n updated=$updated"
  tail -50 "$LOG/render-heating-retry.log" | tee -a "$LOG/orchestrate-retry.log"
fi
log "RETRY DONE $(date -Iseconds)"
