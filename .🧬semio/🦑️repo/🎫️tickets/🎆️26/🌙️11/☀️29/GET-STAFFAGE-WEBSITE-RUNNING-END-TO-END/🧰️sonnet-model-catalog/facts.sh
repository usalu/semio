#!/bin/zsh
# usage: facts.sh  the facts of every clip over 3000 frames (and up to 30000), one asset at a time under its own grant; results in facts.jsonl of the generated folder
D="${0:A:h}"; G="${D:h}/🗑️generated/sonnet-model-catalog"
for a in electric-kettle laptop electricity-meter gas-meter evaporative-humidifier server-rack tower-server toaster shower-head decentralised-hrv-fan kitchen-extractor-hood gas-boiler electric-fan-heater patio-heater vacuum-cleaner; do
  [[ -f "$G/sweep.stop" ]] && exit 0
  "$D/run.sh" 2000 clip-facts.ts "$a" 30000 2>&1 | grep '^{' >> "$G/facts.jsonl"
done
echo '{"done":true}' >> "$G/facts.jsonl"
