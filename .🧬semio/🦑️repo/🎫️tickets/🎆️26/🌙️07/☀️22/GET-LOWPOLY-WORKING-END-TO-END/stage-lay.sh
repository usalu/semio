#!/bin/zsh
# 🧱️ Restores the cut, lays the page graph with a cap time and optional newer subtrees, counts the page type errors and lists them by folder. Usage: stage-lay.sh <name> <HH:MM cap> [<newer marks, comma separated>]   Result: 🗑️generated/types/<name>.json
here=${0:A:h}; cd "$here" || exit 2; out="$here/🗑️generated/types"
python3 -I stage-restore-cut.py > /dev/null
ABSENT_NEWEST=1 NEWER_MARKS="$3" SEALED_TIME=2026-12-28T$2 NEWEST=1 python3 -u -I stage-frontend.py "$out/$1-lay.json" g1-m17 g1-m21 g1-server > "$out/$1-lay.txt" 2>&1
SHOW=0 zsh stage-types.sh ~/.lp/stage "$out/$1.json" > "$out/$1.txt" 2>&1
python3 -I - "$out/$1.json" <<'P'
import json,sys,collections
d=json.load(open(sys.argv[1])); rows=[r for r in d if "🦑️repo" not in r["file"]]
print("page",len(rows),"all",len(d))
c=collections.Counter(r["file"].split("elements/")[-1].split("/")[0] if "elements/" in r["file"] else r["file"][-60:] for r in rows)
for k,v in c.most_common(12): print(v,k)
P
