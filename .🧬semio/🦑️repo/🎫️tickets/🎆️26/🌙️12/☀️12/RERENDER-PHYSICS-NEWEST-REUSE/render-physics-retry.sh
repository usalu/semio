#!/usr/bin/env bash
set +e
cd /Users/niloufarghandehariyoon/Developer/semio
TICKET=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️12/RERENDER-PHYSICS-NEWEST-REUSE"
LOG="$TICKET/🗑️generated"
SCRIPT="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts"
mkdir -p "$LOG" videos/final/de/speaker/rendered
log() { echo "[DEBUG] $*" | tee -a "$LOG/orchestrate-retry.log"; }

CH="videos/final/de/speaker/1/v/PhysicalFundamentals_FullSection.mp4"
BEFORE=$(stat -f '%m' "$CH" 2>/dev/null || echo 0)

log "RETRY BEGIN $(date -Iseconds) chapter_before=$BEFORE"
bun -- "$SCRIPT" render \
  --video physical_fundamentals \
  --chapter PhysicalFundamentals_FullSection \
  --language de --profile final --audience speaker \
  --jobs 1 --output-root ./videos --no-play --log-output \
  2>&1 | tee "$LOG/render-physics-retry.log"
log "render exit=${PIPESTATUS[0]}"

AFTER=$(stat -f '%m' "$CH" 2>/dev/null || echo 0)
log "chapter_after=$AFTER"
if [[ -f "$CH" && "$AFTER" -gt "$BEFORE" ]]; then
  cp -f "$CH" videos/final/de/speaker/1/content.mp4
  cp -f "$CH" videos/final/de/speaker/rendered/Full_Physical_Fundamentals_speaker_de_1080p30.mp4
  ls -lh videos/final/de/speaker/rendered/Full_Physical_Fundamentals_speaker_de_1080p30.mp4 | tee -a "$LOG/orchestrate-retry.log"
  stat -f '%Sm' -t '%Y-%m-%d %H:%M' "$CH" videos/final/de/speaker/rendered/Full_Physical_Fundamentals_speaker_de_1080p30.mp4 | tee -a "$LOG/orchestrate-retry.log"
  log "PUBLISHED fresh chapter"
else
  log "NOT publishing — chapter not newer (assemble likely failed again)"
  # show failure hints
  tail -40 "$LOG/render-physics-retry.log" | tee -a "$LOG/orchestrate-retry.log"
fi
log "RETRY DONE $(date -Iseconds)"
