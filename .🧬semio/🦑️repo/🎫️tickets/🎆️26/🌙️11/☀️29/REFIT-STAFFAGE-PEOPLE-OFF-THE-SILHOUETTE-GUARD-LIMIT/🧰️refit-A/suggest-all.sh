#!/bin/zsh
# 🧭️ The proposer for several people, one light process after the other: suggest-all.sh <id>… writes `$GEN/suggest/<id>.txt` and `ops/<id>.json`.
source "${0:A:h}/env.sh"
mkdir -p "$GEN/suggest"
for a in "$@"; do timeout 1500 zsh "$A/run.sh" suggest.ts "$a" --write > "$GEN/suggest/$a.txt" 2>&1; echo "$a done $(date +%H:%M)" >> "$GEN/suggest/done.txt"; done
