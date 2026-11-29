#!/bin/zsh
# usage (cwd = checkout): help-fixture.sh <stage-name>: regenerates the staged help fixture from the staged catalog with the H203 row generator
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H220
R="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
bun "$T/🧰️scripts/H203/help-rows.ts" "$SP/$1/tree/$R/⚙️operations/🔣️catalog.json" "$SP/gen/$1.json" || exit 1
python3 - "$SP/gen/$1.json" "$SP/$1/tree/$R/⚙️operations/🧪️tests/🧫️fixtures/📖️help/🔣️.json" <<'P'
import json,sys
a=json.load(open(sys.argv[1]))
open(sys.argv[2],"w").write(json.dumps({"version":1,"snapshots":a},ensure_ascii=False,indent=2)+"\n")
P
