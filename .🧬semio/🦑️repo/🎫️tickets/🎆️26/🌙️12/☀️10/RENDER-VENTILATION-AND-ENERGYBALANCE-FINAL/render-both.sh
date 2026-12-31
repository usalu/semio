#!/usr/bin/env bash
set +e
cd /Users/niloufarghandehariyoon/Developer/semio
TICKET=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/RENDER-VENTILATION-AND-ENERGYBALANCE-FINAL"
LOG="$TICKET/🗑️generated"
SCRIPT="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts"
COMMON=(--language de --profile final --audience speaker --force --jobs 1 --output-root ./videos --no-play --log-output)
mkdir -p "$LOG" videos/final/de/speaker/rendered "$LOG/ffmpeg"
log() { echo "[DEBUG] $*" | tee -a "$LOG/orchestrate.log"; }

publish_lesson() {
  local video="$1" lesson="$2" master="$3"; shift 3
  local content="videos/final/de/speaker/${lesson}/content.mp4"
  local list="$LOG/ffmpeg/${video}-chapters.txt"
  : > "$list"
  local c
  for c in "$@"; do
    local clip="videos/final/de/speaker/${lesson}/v/${c}.mp4"
    if [[ -f "$clip" ]]; then
      echo "file '$(pwd)/${clip}'" >> "$list"
    else
      log "MISSING chapter clip ${clip}"
    fi
  done
  if [[ ! -f "$content" ]] || [[ "$(wc -l < "$list" | tr -d ' ')" -gt 0 ]]; then
    # Prefer chapter concat when we have all listed clips (force rebuild of master from chapters)
    local n=$(wc -l < "$list" | tr -d ' ')
    local expect=$#
    if [[ "$n" -eq "$expect" ]]; then
      log "ffmpeg concat ${video} chapters=${n}"
      ffmpeg -y -f concat -safe 0 -i "$list" -c copy "$LOG/ffmpeg/${video}-content.mp4" 2>"$LOG/ffmpeg/${video}-ffmpeg.err"
      if [[ -f "$LOG/ffmpeg/${video}-content.mp4" ]]; then
        mkdir -p "videos/final/de/speaker/${lesson}"
        cp -f "$LOG/ffmpeg/${video}-content.mp4" "$content"
      fi
    fi
  fi
  if [[ -f "$content" ]]; then
    cp -f "$content" "videos/final/de/speaker/rendered/${master}"
    ls -lh "videos/final/de/speaker/rendered/${master}" | tee -a "$LOG/orchestrate.log"
  else
    log "FAILED publish ${master}"
  fi
}

log "BEGIN $(date -Iseconds) free=$(df -h . | awk 'NR==2{print $4}')"

log "START ventilation"
bun -- "$SCRIPT" render --video ventilation "${COMMON[@]}" 2>&1 | tee "$LOG/ventilation.log"
log "ventilation exit=${PIPESTATUS[0]}"
publish_lesson ventilation 2 Full_Ventilation_speaker_de_1080p30.mp4 \
  Ventilation_01_WarumLueften Ventilation_02_Luftmenge Ventilation_03_WaermestromLuft \
  Ventilation_04_NatuerlicheLueftung Ventilation_05_MechanischeLueftung Ventilation_06_Uebergabe

log "START energy_balance"
bun -- "$SCRIPT" render --video energy_balance "${COMMON[@]}" 2>&1 | tee "$LOG/energy_balance.log"
log "energy_balance exit=${PIPESTATUS[0]}"
publish_lesson energy_balance 5 Full_EnergyBalance_speaker_de_1080p30.mp4 \
  EnergyBalance_01_Energiebilanz EnergyBalance_02_RegelwerkKlima EnergyBalance_03_BedarfVsLeistung \
  EnergyBalance_04_NutzZuEndenergie EnergyBalance_05_Primaerenergie EnergyBalance_06_Energieausweis \
  EnergyBalance_07_TheorieVsPraxis

log "ALL DONE $(date -Iseconds)"
ls -lh videos/final/de/speaker/rendered/Full_{Ventilation,EnergyBalance}_speaker_de_1080p30.mp4 | tee -a "$LOG/orchestrate.log"
