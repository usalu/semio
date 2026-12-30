#!/bin/bash
# ⚖️ Dumps the outlines of the former and the current engine and compares them with shapely.
cd "$(dirname "$0")/../.."
G=🗑️generated/speed
node --max-old-space-size=700 --import ./scripts/speed/json.mjs --import ./scripts/speed/baseline.mjs scripts/speed/dump.ts $G/before.json 66
node --max-old-space-size=700 --import ./scripts/speed/json.mjs scripts/speed/dump.ts $G/after.json 66
python3 scripts/speed/compare.py $G/before.json $G/after.json
