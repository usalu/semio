#!/bin/sh
# 🔁️ The rows whose drivers were repaired, one Chrome at a time. usage from the repository root: sh rows-1228.sh <url> <folder for logs>
url=${1:?url} out=${2:?folder}; here=$(cd "$(dirname "$0")" && pwd); bun=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1); mkdir -p "$out"
run() { name=$1; languages=$2; counts=$3; skip=$4; BIM_COUNTS=$counts SKIP=$skip GROUP=features ONLY=$name perl -e 'alarm shift; exec @ARGV' 900 "$bun" "$here/accept-ccx.mjs" "$url" "$out/$name" "$languages" > "$out/$name.log" 2>&1; echo "[rows] $name exit $? $(date +%H:%M:%S)"; }
run title-block en,de "" ""
run millimetres en,de "" ""
run selection en "" ""
run site en export ""
run annotations en export "dimension|spot-|detail-line|insulation|break-line|callout|section-view|filled"
echo "[rows] done"
