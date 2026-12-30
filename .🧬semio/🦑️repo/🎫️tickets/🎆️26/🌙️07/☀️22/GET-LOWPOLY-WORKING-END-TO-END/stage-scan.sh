#!/bin/zsh
# 🔭️ Lays the page graph at several cap times and counts page type errors for each (restores the cut first). Usage: stage-scan.sh <HH:MM> [<HH:MM> ...]   Result: 🗑️generated/types/scan.txt
here=${0:A:h}; cd "$here" || exit 2; out="$here/🗑️generated/types"
for at in "$@"; do
  python3 -I stage-restore-cut.py > /dev/null
  SEALED_TIME=2026-12-28T$at NEWEST=1 python3 -u -I stage-frontend.py "$out/scan-$at-lay.json" g1-m17 g1-m21 g1-server > "$out/scan-$at-lay.txt" 2>&1
  SHOW=0 zsh stage-types.sh ~/.lp/stage "$out/scan-$at.json" > "$out/scan-$at.txt" 2>&1
  python3 -I - "$out/scan-$at.json" "$at" >> "$out/scan.txt" <<'P'
import json,sys
d=json.load(open(sys.argv[1])); print(sys.argv[2], "page", sum("🦑️repo" not in r["file"] for r in d), "all", len(d), flush=True)
P
done
echo finished >> "$out/scan.txt"
