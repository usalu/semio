#!/bin/sh
# 🗺️ Renders every floor plan of a house at a scale plus the shaded 3D sheet: sh plans.sh <slug> <scale>
cd "$(dirname "$0")"; B=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun|head -1)
P=$(python3 -c "import json,sys;a=json.load(open('../assets/$1/🔣️.json'))['asset'];print(','.join(d['id'] for d in a['representations']['$2']['drawings'] if d['kind']=='floor-plan'))")
HOUSE=$1 $B draw.ts $2 set $P
