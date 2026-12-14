#!/bin/sh
# 🔭 Looks at one house rendition under one capacity grant, one scale per process, at 20 px per metre: the look sheet with every validator, then the silhouette like with like; at 1:200 also one pose and one clip
# every scale also checks the bones the realistic drawing does not use (🏠️house-bones.ts), the end the schema (🧰️check.ts --poses)
# sh houses-look.sh <slug> <pose> <clip> ["<scales>"] → ../🗑️generated/futuristic/<slug>-<scale>-*.png and <slug>-look.txt (validators, envelope, silhouettes, peak memory per process)
cd "$(dirname "$0")" || exit 1
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
G="$(cd .. && pwd)/🗑️generated/futuristic"; mkdir -p "$G"
slug=$1; pose=$2; clip=$3; scales=${4:-50 100 200 500}
{
  echo "cd '$PWD'"
  for scale in $scales; do
    px=$(echo "$scale / 50" | bc -l)
    echo "echo '== 1:$scale'; /usr/bin/time -l '$BUN' ./🔭️look-c.ts --asset $slug --scale $scale --px-per-mm $px --row 320 2>&1; /usr/bin/time -l '$BUN' ./🏠️house-silhouette.ts --asset $slug --scale $scale 2>&1; '$BUN' ./🏠️house-bones.ts --asset $slug --scale $scale 2>&1"
    [ "$scale" = 200 ] && echo "echo '== 1:200 pose $pose'; '$BUN' ./🔭️look-c.ts --asset $slug --scale 200 --px-per-mm 4 --row 320 --pose $pose 2>&1; '$BUN' ./🏠️house-silhouette.ts --asset $slug --scale 200 --pose $pose 2>&1; echo '== 1:200 clip $clip'; '$BUN' ./🔭️look-c.ts --asset $slug --scale 200 --px-per-mm 4 --row 320 --clip $clip --t 1 2>&1; '$BUN' ./🏠️house-silhouette.ts --asset $slug --scale 200 --clip $clip --t 1 2>&1"
  done
  echo "echo '== schema'; /usr/bin/time -l '$BUN' ./🧰️check.ts 🏠️houses/$slug --poses 2>&1"
} > "$G/$slug-inner.sh"
repo capacity run --memory=${MEMORY:-1000} --cpu=1 -- sh "$G/$slug-inner.sh" 2>&1 | sed -E 's/^ *([0-9]+)  maximum resident set size/peak memory \1 bytes/' | grep -v "^\[capacity\]\|^ *at \|^written\|^Run \|^Queued\|^Waiting\|^bounds\|^3D envelope rest\| real  .*user\|^ *[0-9]* *[a-z][a-z ]*[a-z]$" | sed -E 's/\(real [^)]*\) //g' | cut -c1-330 > "$G/$slug-look.txt"
rm -f "$G/$slug-inner.sh"
