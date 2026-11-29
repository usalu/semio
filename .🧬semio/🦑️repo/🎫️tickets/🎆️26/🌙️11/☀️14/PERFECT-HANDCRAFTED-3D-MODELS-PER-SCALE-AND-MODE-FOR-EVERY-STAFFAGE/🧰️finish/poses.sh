#!/bin/zsh
# 🤸️ `poses.ts` for assets, one process per asset and scale inside the grant of its caller: poses.sh <label> <id | file.json>… writes `$GEN/<label>/poses-<id>.txt` (the id of a file is its name without `.json`).
source "${0:A:h}/env.sh"
d="$GEN/$1"; mkdir -p "$d"; shift
for a in "$@"; do
  n="${${a:t}%.json}"; : > "$d/poses-$n.txt"
  for s in 50 100 200 500; do timeout 2400 zsh "$F/run.sh" poses.ts "$a" --scales $s >> "$d/poses-$n.txt" 2>&1; done
done
