#!/bin/sh
# 🧩️ Placement again, then features and values scenario by scenario, each under its own alarm, one Chrome at a time. usage from the repository root: sh rest-1228.sh <url> <folder for logs>
url=${1:?url} out=${2:?folder}; here=$(cd "$(dirname "$0")" && pwd); bun=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1); mkdir -p "$out"
run() { name=$1; group=$2; languages=$3; counts=$4; echo "[rest] $name $languages $(date +%H:%M:%S)"; BIM_COUNTS=$counts GROUP=$group ONLY=$name perl -e 'alarm shift; exec @ARGV' 900 "$bun" "$here/accept-ccx.mjs" "$url" "$out/$name" "$languages" > "$out/$name.log" 2>&1; echo "[rest] $name exit $? $(date +%H:%M:%S)"; }
run placement gate en ""
run exports features en ""
run site features en export
run annotations features en export
run selection features en ""
run title-block features en,de ""
run millimetres features en,de ""
run mullions features en,de ""
run section-updating values en,de ""
for k in 1 2 3 4 5 6; do run stale-s$k values en ""; done
run keyboard features de ""
echo "[rest] done"
