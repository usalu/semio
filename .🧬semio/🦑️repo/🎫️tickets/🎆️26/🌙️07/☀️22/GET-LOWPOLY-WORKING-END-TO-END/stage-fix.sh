#!/bin/zsh
# 🔧️ One greedy round: takes the newest version (peers and live, World3dHost/gesture-keys/lowpoly work after 21:00 stays at the cut) of every page file that has a type error, re-lays the graph and counts the errors again. Usage: stage-fix.sh <report-in.json> <name>   Result: 🗑️generated/types/<name>.json and a count line in fix.txt
here=${0:A:h}; cd "$here" || exit 2; out="$here/🗑️generated/types"
python3 -I - "$1" "$out/$2-force.json" <<'P'
import json,sys
rows=json.load(open(sys.argv[1]))
files=sorted({r["file"] for r in rows if "🦑️repo" not in r["file"] and "🤖️generated" not in r["file"]})
json.dump(files,open(sys.argv[2],"w")); print(len(files),"files forced")
P
FORCE_FILE="$out/$2-force.json" SEALED_TIME=2026-12-28T16:16 NEWEST=1 python3 -u -I stage-frontend.py "$out/$2-lay.json" g1-m17 g1-m21 g1-server > "$out/$2-lay.txt" 2>&1
SHOW=0 zsh stage-types.sh ~/.lp/stage "$out/$2.json" > "$out/$2.txt" 2>&1
python3 -I - "$out/$2.json" "$2" >> "$out/fix.txt" <<'P'
import json,sys
d=json.load(open(sys.argv[1])); print(sys.argv[2],"page",sum("🦑️repo" not in r["file"] for r in d),"all",len(d),flush=True)
P
