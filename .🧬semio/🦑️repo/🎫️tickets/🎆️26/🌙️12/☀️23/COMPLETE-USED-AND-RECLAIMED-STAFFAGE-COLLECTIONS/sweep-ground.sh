#!/bin/zsh
# 🕳️ Sweeps all 75 assets (or the slugs given): lowest points in every pose and clip (`ground.ts`, 5 mm limit) for the realistic model and the five styles, and 2D against 3D in every pose (`prove-every-pose.ts`). One summary line per measurement in `🗑️generated/sweep/all.txt`, `SWEEPDONE` at the end.
cd "${0:A:h}"; export BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); mkdir -p 🗑️generated/sweep; : > 🗑️generated/sweep/all.txt
slugs=("$@"); [ $# = 0 ] && slugs=($(python3 -c "import json;print(*[r['slug'] for r in json.load(open('assign.json'))])"))
for s in $slugs; do print "$s pose"; for t in realistic goofy aquarell manga futuristic retro; do print "$s $t"; done; done | xargs -P 4 -L 1 zsh -c '
  if [ $2 = pose ]; then line=$($BUN prove-every-pose.ts $1 2>&1 | grep "worst IoU"); elif [ $2 = realistic ]; then line=$($BUN ground.ts $1 --limit 0.005 2>&1 | grep "states per scale"); else line=$($BUN ground.ts $1 --style $2 --limit 0.005 2>&1 | grep "states per scale"); fi
  print -r -- "$1 $2 | ${line:-NO RESULT}" >> 🗑️generated/sweep/all.txt' _
echo SWEEPDONE >> 🗑️generated/sweep/all.txt
