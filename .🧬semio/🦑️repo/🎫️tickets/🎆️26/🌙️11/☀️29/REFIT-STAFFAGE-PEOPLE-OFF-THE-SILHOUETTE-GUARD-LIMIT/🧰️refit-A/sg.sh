#!/bin/zsh
# 🧭️ The proposer for one person in the background, on the file the lane found (the backup of the first write when there is one): sg.sh <id> [scales] writes `$GEN/suggest/<id>.txt`, ends it with `END`.
source "${0:A:h}/env.sh"
src=(); [[ -f "$GEN/backup/$1.json" ]] && src=(--in "$GEN/backup/$1.json")
{ timeout 1500 zsh "$A/run.sh" suggest.ts "$1" $src --scales "${2:-50,100,200,500}" --write 2>&1 | cut -c1-600; echo END; } > "$GEN/suggest/$1.txt"
