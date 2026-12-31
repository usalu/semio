#!/usr/bin/env bash
set +e
cd /Users/niloufarghandehariyoon/Developer/semio
TICKET=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️12/RERENDER-PHYSICS-NEWEST-REUSE"
LOG="$TICKET/🗑️generated"
SCRIPT="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts"
mkdir -p "$LOG" videos/final/de/speaker/rendered
log() { echo "[DEBUG] $*" | tee -a "$LOG/orchestrate.log"; }

log "BEGIN $(date -Iseconds) free=$(df -h . | awk 'NR==2{print $4}')"
log "Render physical_fundamentals WITHOUT --force (reuse fresh segments)"
bun -- "$SCRIPT" render \
  --video physical_fundamentals \
  --chapter PhysicalFundamentals_FullSection \
  --language de --profile final --audience speaker \
  --jobs 1 --output-root ./videos --no-play --log-output \
  2>&1 | tee "$LOG/render-physics.log"
log "render exit=${PIPESTATUS[0]}"

# Prefer chapter clip as content if pipeline content missing/stale
CH="videos/final/de/speaker/1/v/PhysicalFundamentals_FullSection.mp4"
CONTENT="videos/final/de/speaker/1/content.mp4"
MASTER="videos/final/de/speaker/rendered/Full_Physical_Fundamentals_speaker_de_1080p30.mp4"
if [[ -f "$CH" ]]; then
  cp -f "$CH" "$CONTENT"
  cp -f "$CH" "$MASTER"
  ls -lh "$MASTER" | tee -a "$LOG/orchestrate.log"
  stat -f '%Sm' -t '%Y-%m-%d %H:%M' "$MASTER" | tee -a "$LOG/orchestrate.log"
else
  log "MISSING chapter clip"
fi
log "ALL DONE $(date -Iseconds)"
