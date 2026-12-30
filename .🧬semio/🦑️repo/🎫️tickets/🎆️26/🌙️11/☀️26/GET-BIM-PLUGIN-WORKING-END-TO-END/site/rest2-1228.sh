#!/bin/sh
# 🧩️ What rest-1228.sh had not reached: the section's updating mark, the stale values and the German keyboard. usage from the repository root: sh rest2-1228.sh <url> <folder for logs>
url=${1:?url} out=${2:?folder}; here=$(cd "$(dirname "$0")" && pwd); bun=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
run() { name=$1; group=$2; languages=$3; echo "[rest] $name $languages $(date +%H:%M:%S)"; GROUP=$group ONLY=$name perl -e 'alarm shift; exec @ARGV' 500 "$bun" "$here/accept-ccx.mjs" "$url" "$out/$name" "$languages" > "$out/$name.log" 2>&1; echo "[rest] $name exit $? $(date +%H:%M:%S)"; }
run section-updating values en,de
for k in 1 2 4 5 6 3; do run stale-s$k values en; done
run keyboard features de
echo "[rest] done"
