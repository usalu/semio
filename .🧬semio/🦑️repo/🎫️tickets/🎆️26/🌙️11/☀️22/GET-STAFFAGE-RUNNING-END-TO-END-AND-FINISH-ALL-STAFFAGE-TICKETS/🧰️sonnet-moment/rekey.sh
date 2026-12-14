#!/bin/zsh
# 🧪️ Per asset: measure, key, re-measure, gate. rekey.sh <asset id> [<clip id>]
# 1. measure: the clips over tolerance and why (lateral = needs the sideways channel and a keyed pelvis shift, along = pitch, polygon = shared load)
# 2. key (prototype, writes nothing without --write): sway.ts opens swayMinM/swayMaxM on the root joint and keys dz, the hip abduction and the foot roll per key
# 3. gate: the check CLI with --moments gate must be clean (✓) before the asset is done
L="${0:A:h}"
R=/Users/ueli/Documents/semio
S="🎓️teaching/🏛️architecture/🧍️staffage"
cd "$R" || exit 1
repo capacity run --memory=1200 --language=en -- repo tools exec bun -- "$S/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts" --asset "$1" --samples 9
repo capacity run --memory=1200 --language=en -- repo tools exec bun -- "$L/sway.ts" "$1" ${2:+--clip "$2"}
repo capacity run --memory=1200 --language=en -- repo tools exec bun -- "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$1" --moments gate
