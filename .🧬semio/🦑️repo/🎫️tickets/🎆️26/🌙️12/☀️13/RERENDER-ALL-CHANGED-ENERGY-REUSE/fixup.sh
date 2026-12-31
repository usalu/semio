#!/usr/bin/env bash
set +e
cd /Users/niloufarghandehariyoon/Developer/semio
TICKET=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/RERENDER-ALL-CHANGED-ENERGY-REUSE"
LOG="$TICKET/🗑️generated"
SCRIPT="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts"
COMMON=(--language de --profile final --audience speaker --jobs 1 --output-root ./videos --no-play --log-output)
mkdir -p "$LOG" "$LOG/ffmpeg"
log() { echo "[DEBUG] $*" | tee -a "$LOG/fixup.log"; }

publish() {
  local name="$1" idx="$2" master="$3"; shift 3
  local list="$LOG/ffmpeg/${name}-chapters.txt"
  : > "$list"
  local newest=0 n=0
  for c in "$@"; do
    clip="videos/final/de/speaker/${idx}/v/${c}.mp4"
    if [[ -f "$clip" ]]; then
      echo "file '$(pwd)/${clip}'" >> "$list"
      t=$(stat -f '%m' "$clip")
      (( t > newest )) && newest=$t
      n=$((n+1))
    else
      log "MISSING $clip"
    fi
  done
  local before=$(stat -f '%m' "$master" 2>/dev/null || echo 0)
  if [[ "$n" -eq "$#" && "$newest" -gt "$before" ]]; then
    ffmpeg -y -f concat -safe 0 -i "$list" -c copy "$LOG/ffmpeg/${name}-content.mp4" 2>"$LOG/ffmpeg/${name}-fixup.err"
    mkdir -p "videos/final/de/speaker/${idx}"
    cp -f "$LOG/ffmpeg/${name}-content.mp4" "videos/final/de/speaker/${idx}/content.mp4"
    cp -f "$LOG/ffmpeg/${name}-content.mp4" "$master"
    ls -lh "$master" | tee -a "$LOG/fixup.log"
    log "PUBLISHED $name"
  else
    log "SKIP publish $name n=$n need=$# newest=$newest before=$before"
  fi
}

log "BEGIN fixup $(date -Iseconds)"

log "START physics physical_fundamentals"
bun -- "$SCRIPT" render --video physical_fundamentals --chapter PhysicalFundamentals_FullSection \
  "${COMMON[@]}" 2>&1 | tee "$LOG/render-physics-fixup.log"
log "physics exit=${PIPESTATUS[0]}"
publish physics 1 "videos/final/de/speaker/rendered/Full_Physical_Fundamentals_speaker_de_1080p30.mp4" \
  PhysicalFundamentals_FullSection

log "START Heating_06 retry"
bun -- "$SCRIPT" render --video heating --chapter Heating_06_FinalCalculation \
  "${COMMON[@]}" 2>&1 | tee "$LOG/render-heating06-fixup.log"
log "heating06 exit=${PIPESTATUS[0]}"
publish heating 3 "videos/final/de/speaker/rendered/Full_Heating_Demand_speaker_de_1080p30.mp4" \
  Heating_01_Introduction Heating_02_Conduction Heating_03_Convection \
  Heating_04_InternalGains Heating_05_Solar Heating_06_FinalCalculation

log "START energy_balance failed chapters retry"
bun -- "$SCRIPT" render --video energy_balance \
  --chapter EnergyBalance_02_RegelwerkKlima \
  --chapter EnergyBalance_07_TheorieVsPraxis \
  "${COMMON[@]}" 2>&1 | tee "$LOG/render-energy-fixup.log"
log "energy fixup exit=${PIPESTATUS[0]}"
publish energy_balance 5 "videos/final/de/speaker/rendered/Full_EnergyBalance_speaker_de_1080p30.mp4" \
  EnergyBalance_01_Energiebilanz EnergyBalance_02_RegelwerkKlima EnergyBalance_03_BedarfVsLeistung \
  EnergyBalance_04_NutzZuEndenergie EnergyBalance_05_Primaerenergie EnergyBalance_06_Energieausweis \
  EnergyBalance_07_TheorieVsPraxis

log "ALL DONE fixup $(date -Iseconds)"
