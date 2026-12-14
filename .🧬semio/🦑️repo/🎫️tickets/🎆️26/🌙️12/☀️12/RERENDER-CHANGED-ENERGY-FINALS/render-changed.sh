#!/usr/bin/env bash
set +e
cd /Users/niloufarghandehariyoon/Developer/semio
TICKET=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️12/RERENDER-CHANGED-ENERGY-FINALS"
LOG="$TICKET/🗑️generated"
SCRIPT="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts"
COMMON=(--language de --profile final --audience speaker --force --jobs 1 --output-root ./videos --no-play --log-output)
mkdir -p "$LOG" "$LOG/ffmpeg" videos/final/de/speaker/rendered
log() { echo "[DEBUG] $*" | tee -a "$LOG/orchestrate.log"; }

render_chapters() {
  local video="$1"; shift
  log "START ${video} chapters=$* free=$(df -h . | awk 'NR==2{print $4}')"
  local args=()
  local c
  for c in "$@"; do args+=(--chapter "$c"); done
  bun -- "$SCRIPT" render --video "$video" "${args[@]}" "${COMMON[@]}" 2>&1 | tee "$LOG/render-${video}.log"
  log "DONE ${video} exit=${PIPESTATUS[0]}"
}

publish() {
  local video="$1" lesson="$2" master="$3"; shift 3
  local list="$LOG/ffmpeg/${video}-chapters.txt"
  : > "$list"
  local c
  for c in "$@"; do
    local clip="videos/final/de/speaker/${lesson}/v/${c}.mp4"
    if [[ -f "$clip" ]]; then
      echo "file '$(pwd)/${clip}'" >> "$list"
    else
      log "MISSING ${clip}"
    fi
  done
  local n=$(wc -l < "$list" | tr -d ' ')
  if [[ "$n" -ne $# ]]; then
    log "SKIP publish ${master} have=${n} want=$#"
    return 1
  fi
  ffmpeg -y -f concat -safe 0 -i "$list" -c copy "$LOG/ffmpeg/${video}-content.mp4" 2>"$LOG/ffmpeg/${video}-ffmpeg.err"
  mkdir -p "videos/final/de/speaker/${lesson}"
  cp -f "$LOG/ffmpeg/${video}-content.mp4" "videos/final/de/speaker/${lesson}/content.mp4"
  cp -f "$LOG/ffmpeg/${video}-content.mp4" "videos/final/de/speaker/rendered/${master}"
  ls -lh "videos/final/de/speaker/rendered/${master}" | tee -a "$LOG/orchestrate.log"
}

log "BEGIN $(date -Iseconds) free=$(df -h . | awk 'NR==2{print $4}')"

render_chapters physical_fundamentals PhysicalFundamentals_FullSection
publish physical_fundamentals 1 Full_Physical_Fundamentals_speaker_de_1080p30.mp4 \
  PhysicalFundamentals_FullSection

render_chapters heating \
  Heating_01_Introduction Heating_02_Conduction Heating_05_Solar Heating_06_FinalCalculation
publish heating 3 Full_Heating_Demand_speaker_de_1080p30.mp4 \
  Heating_01_Introduction Heating_02_Conduction Heating_03_Convection \
  Heating_04_InternalGains Heating_05_Solar Heating_06_FinalCalculation

render_chapters cooling \
  Cooling_01_HeatingVsCooling Cooling_02_InternalGains Cooling_03_TransmissionHumidity \
  Cooling_04_SolarRadiation Cooling_06_Sommerstrategie
publish cooling 4 Full_Cooling_speaker_de_1080p30.mp4 \
  Cooling_01_HeatingVsCooling Cooling_02_InternalGains Cooling_03_TransmissionHumidity \
  Cooling_04_SolarRadiation Cooling_05_Systemauslegung Cooling_06_Sommerstrategie

render_chapters ventilation Ventilation_04_NatuerlicheLueftung
publish ventilation 2 Full_Ventilation_speaker_de_1080p30.mp4 \
  Ventilation_01_WarumLueften Ventilation_02_Luftmenge Ventilation_03_WaermestromLuft \
  Ventilation_04_NatuerlicheLueftung Ventilation_05_MechanischeLueftung Ventilation_06_Uebergabe

render_chapters energy_balance \
  EnergyBalance_01_Energiebilanz EnergyBalance_02_RegelwerkKlima EnergyBalance_03_BedarfVsLeistung \
  EnergyBalance_05_Primaerenergie EnergyBalance_07_TheorieVsPraxis
publish energy_balance 5 Full_EnergyBalance_speaker_de_1080p30.mp4 \
  EnergyBalance_01_Energiebilanz EnergyBalance_02_RegelwerkKlima EnergyBalance_03_BedarfVsLeistung \
  EnergyBalance_04_NutzZuEndenergie EnergyBalance_05_Primaerenergie EnergyBalance_06_Energieausweis \
  EnergyBalance_07_TheorieVsPraxis

log "ALL DONE $(date -Iseconds)"
ls -lh videos/final/de/speaker/rendered/Full_{Physical_Fundamentals,Ventilation,Heating_Demand,Cooling,EnergyBalance}_speaker_de_1080p30.mp4 | tee -a "$LOG/orchestrate.log"
