#!/usr/bin/env bash
set +e
cd /Users/niloufarghandehariyoon/Developer/semio
TICKET=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/RERENDER-ALL-CHANGED-ENERGY-REUSE"
LOG="$TICKET/🗑️generated"
SCRIPT="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts"
COMMON=(--language de --profile final --audience speaker --jobs 1 --output-root ./videos --no-play --log-output)
mkdir -p "$LOG" "$LOG/ffmpeg" videos/final/de/speaker/rendered
log() { echo "[DEBUG] $*" | tee -a "$LOG/orchestrate.log"; }
log "BEGIN $(date -Iseconds)"

log "START physics chapters: PhysicalFundamentals_FullSection"
BEFORE=$(stat -f '%m' "videos/final/de/speaker/rendered/Full_Physical_Fundamentals_speaker_de_1080p30.mp4" 2>/dev/null || echo 0)
bun -- "$SCRIPT" render --video physical_fundamentals --chapter PhysicalFundamentals_FullSection "${COMMON[@]}" 2>&1 | tee "$LOG/render-physics.log"
log "render physics exit=${PIPESTATUS[0]}"
LIST="$LOG/ffmpeg/physics-chapters.txt"
: > "$LIST"
newest=0
for c in PhysicalFundamentals_FullSection; do
  clip="videos/final/de/speaker/1/v/${c}.mp4"
  if [[ -f "$clip" ]]; then
    echo "file '$(pwd)/${clip}'" >> "$LIST"
    t=$(stat -f '%m' "$clip")
    (( t > newest )) && newest=$t
  else
    log "MISSING $clip"
  fi
done
n=$(wc -l < "$LIST" | tr -d ' ')
need=1
if [[ "$n" -eq "$need" && "$newest" -gt "$BEFORE" ]]; then
  ffmpeg -y -f concat -safe 0 -i "$LIST" -c copy "$LOG/ffmpeg/physics-content.mp4" 2>"$LOG/ffmpeg/physics.err"
  mkdir -p "videos/final/de/speaker/1"
  cp -f "$LOG/ffmpeg/physics-content.mp4" "videos/final/de/speaker/1/content.mp4"
  cp -f "$LOG/ffmpeg/physics-content.mp4" "videos/final/de/speaker/rendered/Full_Physical_Fundamentals_speaker_de_1080p30.mp4"
  ls -lh "videos/final/de/speaker/rendered/Full_Physical_Fundamentals_speaker_de_1080p30.mp4" | tee -a "$LOG/orchestrate.log"
  stat -f '%Sm' -t '%Y-%m-%d %H:%M' "videos/final/de/speaker/rendered/Full_Physical_Fundamentals_speaker_de_1080p30.mp4" | tee -a "$LOG/orchestrate.log"
  log "PUBLISHED physics"
else
  log "SKIP publish physics n=$n need=$need newest=$newest before=$BEFORE"
fi

log "START ventilation chapters: Ventilation_01_WarumLueften Ventilation_02_Luftmenge Ventilation_03_WaermestromLuft Ventilation_04_NatuerlicheLueftung Ventilation_05_MechanischeLueftung Ventilation_06_Uebergabe"
BEFORE=$(stat -f '%m' "videos/final/de/speaker/rendered/Full_Ventilation_speaker_de_1080p30.mp4" 2>/dev/null || echo 0)
bun -- "$SCRIPT" render --video ventilation --chapter Ventilation_01_WarumLueften --chapter Ventilation_02_Luftmenge --chapter Ventilation_03_WaermestromLuft --chapter Ventilation_04_NatuerlicheLueftung --chapter Ventilation_05_MechanischeLueftung --chapter Ventilation_06_Uebergabe "${COMMON[@]}" 2>&1 | tee "$LOG/render-ventilation.log"
log "render ventilation exit=${PIPESTATUS[0]}"
LIST="$LOG/ffmpeg/ventilation-chapters.txt"
: > "$LIST"
newest=0
for c in Ventilation_01_WarumLueften Ventilation_02_Luftmenge Ventilation_03_WaermestromLuft Ventilation_04_NatuerlicheLueftung Ventilation_05_MechanischeLueftung Ventilation_06_Uebergabe; do
  clip="videos/final/de/speaker/2/v/${c}.mp4"
  if [[ -f "$clip" ]]; then
    echo "file '$(pwd)/${clip}'" >> "$LIST"
    t=$(stat -f '%m' "$clip")
    (( t > newest )) && newest=$t
  else
    log "MISSING $clip"
  fi
done
n=$(wc -l < "$LIST" | tr -d ' ')
need=6
if [[ "$n" -eq "$need" && "$newest" -gt "$BEFORE" ]]; then
  ffmpeg -y -f concat -safe 0 -i "$LIST" -c copy "$LOG/ffmpeg/ventilation-content.mp4" 2>"$LOG/ffmpeg/ventilation.err"
  mkdir -p "videos/final/de/speaker/2"
  cp -f "$LOG/ffmpeg/ventilation-content.mp4" "videos/final/de/speaker/2/content.mp4"
  cp -f "$LOG/ffmpeg/ventilation-content.mp4" "videos/final/de/speaker/rendered/Full_Ventilation_speaker_de_1080p30.mp4"
  ls -lh "videos/final/de/speaker/rendered/Full_Ventilation_speaker_de_1080p30.mp4" | tee -a "$LOG/orchestrate.log"
  stat -f '%Sm' -t '%Y-%m-%d %H:%M' "videos/final/de/speaker/rendered/Full_Ventilation_speaker_de_1080p30.mp4" | tee -a "$LOG/orchestrate.log"
  log "PUBLISHED ventilation"
else
  log "SKIP publish ventilation n=$n need=$need newest=$newest before=$BEFORE"
fi

log "START heating chapters: Heating_01_Introduction Heating_02_Conduction Heating_03_Convection Heating_04_InternalGains Heating_05_Solar Heating_06_FinalCalculation"
BEFORE=$(stat -f '%m' "videos/final/de/speaker/rendered/Full_Heating_Demand_speaker_de_1080p30.mp4" 2>/dev/null || echo 0)
bun -- "$SCRIPT" render --video heating --chapter Heating_01_Introduction --chapter Heating_02_Conduction --chapter Heating_03_Convection --chapter Heating_04_InternalGains --chapter Heating_05_Solar --chapter Heating_06_FinalCalculation "${COMMON[@]}" 2>&1 | tee "$LOG/render-heating.log"
log "render heating exit=${PIPESTATUS[0]}"
LIST="$LOG/ffmpeg/heating-chapters.txt"
: > "$LIST"
newest=0
for c in Heating_01_Introduction Heating_02_Conduction Heating_03_Convection Heating_04_InternalGains Heating_05_Solar Heating_06_FinalCalculation; do
  clip="videos/final/de/speaker/3/v/${c}.mp4"
  if [[ -f "$clip" ]]; then
    echo "file '$(pwd)/${clip}'" >> "$LIST"
    t=$(stat -f '%m' "$clip")
    (( t > newest )) && newest=$t
  else
    log "MISSING $clip"
  fi
done
n=$(wc -l < "$LIST" | tr -d ' ')
need=6
if [[ "$n" -eq "$need" && "$newest" -gt "$BEFORE" ]]; then
  ffmpeg -y -f concat -safe 0 -i "$LIST" -c copy "$LOG/ffmpeg/heating-content.mp4" 2>"$LOG/ffmpeg/heating.err"
  mkdir -p "videos/final/de/speaker/3"
  cp -f "$LOG/ffmpeg/heating-content.mp4" "videos/final/de/speaker/3/content.mp4"
  cp -f "$LOG/ffmpeg/heating-content.mp4" "videos/final/de/speaker/rendered/Full_Heating_Demand_speaker_de_1080p30.mp4"
  ls -lh "videos/final/de/speaker/rendered/Full_Heating_Demand_speaker_de_1080p30.mp4" | tee -a "$LOG/orchestrate.log"
  stat -f '%Sm' -t '%Y-%m-%d %H:%M' "videos/final/de/speaker/rendered/Full_Heating_Demand_speaker_de_1080p30.mp4" | tee -a "$LOG/orchestrate.log"
  log "PUBLISHED heating"
else
  log "SKIP publish heating n=$n need=$need newest=$newest before=$BEFORE"
fi

log "START cooling chapters: Cooling_05_Systemauslegung"
BEFORE=$(stat -f '%m' "videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4" 2>/dev/null || echo 0)
bun -- "$SCRIPT" render --video cooling --chapter Cooling_05_Systemauslegung "${COMMON[@]}" 2>&1 | tee "$LOG/render-cooling.log"
log "render cooling exit=${PIPESTATUS[0]}"
LIST="$LOG/ffmpeg/cooling-chapters.txt"
: > "$LIST"
newest=0
for c in Cooling_01_HeatingVsCooling Cooling_02_InternalGains Cooling_03_TransmissionHumidity Cooling_04_SolarRadiation Cooling_05_Systemauslegung Cooling_06_Sommerstrategie; do
  clip="videos/final/de/speaker/4/v/${c}.mp4"
  if [[ -f "$clip" ]]; then
    echo "file '$(pwd)/${clip}'" >> "$LIST"
    t=$(stat -f '%m' "$clip")
    (( t > newest )) && newest=$t
  else
    log "MISSING $clip"
  fi
done
n=$(wc -l < "$LIST" | tr -d ' ')
need=6
if [[ "$n" -eq "$need" && "$newest" -gt "$BEFORE" ]]; then
  ffmpeg -y -f concat -safe 0 -i "$LIST" -c copy "$LOG/ffmpeg/cooling-content.mp4" 2>"$LOG/ffmpeg/cooling.err"
  mkdir -p "videos/final/de/speaker/4"
  cp -f "$LOG/ffmpeg/cooling-content.mp4" "videos/final/de/speaker/4/content.mp4"
  cp -f "$LOG/ffmpeg/cooling-content.mp4" "videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4"
  ls -lh "videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4" | tee -a "$LOG/orchestrate.log"
  stat -f '%Sm' -t '%Y-%m-%d %H:%M' "videos/final/de/speaker/rendered/Full_Cooling_speaker_de_1080p30.mp4" | tee -a "$LOG/orchestrate.log"
  log "PUBLISHED cooling"
else
  log "SKIP publish cooling n=$n need=$need newest=$newest before=$BEFORE"
fi

log "START energy_balance chapters: EnergyBalance_01_Energiebilanz EnergyBalance_02_RegelwerkKlima EnergyBalance_03_BedarfVsLeistung EnergyBalance_04_NutzZuEndenergie EnergyBalance_05_Primaerenergie EnergyBalance_06_Energieausweis EnergyBalance_07_TheorieVsPraxis"
BEFORE=$(stat -f '%m' "videos/final/de/speaker/rendered/Full_EnergyBalance_speaker_de_1080p30.mp4" 2>/dev/null || echo 0)
bun -- "$SCRIPT" render --video energy_balance --chapter EnergyBalance_01_Energiebilanz --chapter EnergyBalance_02_RegelwerkKlima --chapter EnergyBalance_03_BedarfVsLeistung --chapter EnergyBalance_04_NutzZuEndenergie --chapter EnergyBalance_05_Primaerenergie --chapter EnergyBalance_06_Energieausweis --chapter EnergyBalance_07_TheorieVsPraxis "${COMMON[@]}" 2>&1 | tee "$LOG/render-energy_balance.log"
log "render energy_balance exit=${PIPESTATUS[0]}"
LIST="$LOG/ffmpeg/energy_balance-chapters.txt"
: > "$LIST"
newest=0
for c in EnergyBalance_01_Energiebilanz EnergyBalance_02_RegelwerkKlima EnergyBalance_03_BedarfVsLeistung EnergyBalance_04_NutzZuEndenergie EnergyBalance_05_Primaerenergie EnergyBalance_06_Energieausweis EnergyBalance_07_TheorieVsPraxis; do
  clip="videos/final/de/speaker/5/v/${c}.mp4"
  if [[ -f "$clip" ]]; then
    echo "file '$(pwd)/${clip}'" >> "$LIST"
    t=$(stat -f '%m' "$clip")
    (( t > newest )) && newest=$t
  else
    log "MISSING $clip"
  fi
done
n=$(wc -l < "$LIST" | tr -d ' ')
need=7
if [[ "$n" -eq "$need" && "$newest" -gt "$BEFORE" ]]; then
  ffmpeg -y -f concat -safe 0 -i "$LIST" -c copy "$LOG/ffmpeg/energy_balance-content.mp4" 2>"$LOG/ffmpeg/energy_balance.err"
  mkdir -p "videos/final/de/speaker/5"
  cp -f "$LOG/ffmpeg/energy_balance-content.mp4" "videos/final/de/speaker/5/content.mp4"
  cp -f "$LOG/ffmpeg/energy_balance-content.mp4" "videos/final/de/speaker/rendered/Full_EnergyBalance_speaker_de_1080p30.mp4"
  ls -lh "videos/final/de/speaker/rendered/Full_EnergyBalance_speaker_de_1080p30.mp4" | tee -a "$LOG/orchestrate.log"
  stat -f '%Sm' -t '%Y-%m-%d %H:%M' "videos/final/de/speaker/rendered/Full_EnergyBalance_speaker_de_1080p30.mp4" | tee -a "$LOG/orchestrate.log"
  log "PUBLISHED energy_balance"
else
  log "SKIP publish energy_balance n=$n need=$need newest=$newest before=$BEFORE"
fi
log "ALL DONE $(date -Iseconds)"
