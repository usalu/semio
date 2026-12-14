#!/usr/bin/env bash
set +e
cd /Users/niloufarghandehariyoon/Developer/semio
TICKET=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/RERENDER-ENERGYBALANCE-NEWEST-REUSE"
LOG="$TICKET/🗑️generated"
SCRIPT="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts"
COMMON=(--language de --profile final --audience speaker --jobs 1 --output-root ./videos --no-play --log-output)
mkdir -p "$LOG" "$LOG/ffmpeg" videos/final/de/speaker/rendered
log() { echo "[DEBUG] $*" | tee -a "$LOG/orchestrate.log"; }

MASTER="videos/final/de/speaker/rendered/Full_EnergyBalance_speaker_de_1080p30.mp4"
BEFORE=$(stat -f '%m' "$MASTER" 2>/dev/null || echo 0)
log "BEGIN $(date -Iseconds) master_before=$BEFORE free=$(df -h . | awk 'NR==2{print $4}')"
log "START energy_balance (no --force)"

bun -- "$SCRIPT" render --video energy_balance \
  --chapter EnergyBalance_01_Energiebilanz \
  --chapter EnergyBalance_02_RegelwerkKlima \
  --chapter EnergyBalance_03_BedarfVsLeistung \
  --chapter EnergyBalance_04_NutzZuEndenergie \
  --chapter EnergyBalance_05_Primaerenergie \
  --chapter EnergyBalance_06_Energieausweis \
  --chapter EnergyBalance_07_TheorieVsPraxis \
  "${COMMON[@]}" 2>&1 | tee "$LOG/render-energy_balance.log"
log "render exit=${PIPESTATUS[0]}"

LIST="$LOG/ffmpeg/energy-chapters.txt"
: > "$LIST"
for c in EnergyBalance_01_Energiebilanz \
         EnergyBalance_02_RegelwerkKlima \
         EnergyBalance_03_BedarfVsLeistung \
         EnergyBalance_04_NutzZuEndenergie \
         EnergyBalance_05_Primaerenergie \
         EnergyBalance_06_Energieausweis \
         EnergyBalance_07_TheorieVsPraxis; do
  clip="videos/final/de/speaker/5/v/${c}.mp4"
  if [[ -f "$clip" ]]; then
    echo "file '$(pwd)/${clip}'" >> "$LIST"
  else
    log "MISSING $clip"
  fi
done
n=$(wc -l < "$LIST" | tr -d ' ')
# publish if all chapters present; prefer when any chapter newer than previous master
newest=0
for c in EnergyBalance_01_Energiebilanz \
         EnergyBalance_02_RegelwerkKlima \
         EnergyBalance_03_BedarfVsLeistung \
         EnergyBalance_04_NutzZuEndenergie \
         EnergyBalance_05_Primaerenergie \
         EnergyBalance_06_Energieausweis \
         EnergyBalance_07_TheorieVsPraxis; do
  clip="videos/final/de/speaker/5/v/${c}.mp4"
  [[ -f "$clip" ]] || continue
  t=$(stat -f '%m' "$clip")
  (( t > newest )) && newest=$t
done
if [[ "$n" -eq 7 && "$newest" -gt "$BEFORE" ]]; then
  ffmpeg -y -f concat -safe 0 -i "$LIST" -c copy "$LOG/ffmpeg/energy-content.mp4" 2>"$LOG/ffmpeg/energy.err"
  mkdir -p videos/final/de/speaker/5
  cp -f "$LOG/ffmpeg/energy-content.mp4" videos/final/de/speaker/5/content.mp4
  cp -f "$LOG/ffmpeg/energy-content.mp4" "$MASTER"
  ls -lh "$MASTER" | tee -a "$LOG/orchestrate.log"
  stat -f '%Sm' -t '%Y-%m-%d %H:%M' "$MASTER" | tee -a "$LOG/orchestrate.log"
  log "PUBLISHED"
else
  log "SKIP publish n=$n newest=$newest before=$BEFORE"
fi
log "ALL DONE $(date -Iseconds)"
