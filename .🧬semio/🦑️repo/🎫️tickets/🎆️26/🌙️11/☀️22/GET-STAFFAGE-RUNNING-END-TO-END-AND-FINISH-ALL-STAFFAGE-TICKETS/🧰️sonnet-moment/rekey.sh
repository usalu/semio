#!/bin/zsh
# 🧪️ Per asset: measure, key the sideways sway, re-measure, gate. rekey.sh <asset id> [<clip id>]
# 1. measure: the clips whose contacts cannot give the wrench and why (lateral = centre of pressure outside the hull sideways, along = pitch, yaw = free moment beyond the torsional friction)
# 2. key (writes nothing without --write): the sway keyer of T/🧰️sonnet-keyer opens swayMinM/swayMaxM on the root joint and keys dz, the hip abduction and the foot roll per key
# 3. gate: the check CLI with --moments gate must be clean (✓) before the asset is done
L="${0:A:h}"
R=/Users/ueli/Documents/semio
S="🎓️teaching/🏛️architecture/🧍️staffage"
cd "$R" || exit 1
repo capacity run --memory=1200 --language=en -- repo tools exec bun -- "$S/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts" --asset "$1" --samples 9
repo capacity run --memory=1200 --language=en -- repo tools exec bun -- "$S/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🎹️keyer/🟦️.ts" --asset "$1" ${2:+--clip "$2"} --samples 9 --list
repo capacity run --memory=1200 --language=en -- repo tools exec bun -- "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$1" --moments gate
