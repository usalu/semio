#!/bin/sh
# 🚦️ The release gate, one Chrome at a time, each script under its own alarm. usage from the repository root: FIRST=<published folder> SECOND=<new folder> sh gate-1228.sh <url> <folder for logs>
url=${1:?url} out=${2:?folder}; here=$(cd "$(dirname "$0")" && pwd); bun=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1); mkdir -p "$out"
run() { name=$1; limit=$2; shift 2; echo "[gate] $name $(date +%H:%M:%S)"; perl -e 'alarm shift; exec @ARGV' "$limit" "$@" > "$out/$name.log" 2>&1; echo "[gate] $name exit $? $(date +%H:%M:%S)"; }
run wall3d 200 "$bun" "$here/wall3d.mjs" "$url" "$out/wall3d"
run typed 300 "$bun" "$here/typed-entry.mjs" "$url" "$out/typed" en,de
run first 200 "$bun" "$here/first-visit.mjs" "$url" "$out/first" 2
run placement 800 env GROUP=gate ONLY=placement "$bun" "$here/accept-ccx.mjs" "$url" "$out/gate" en
run keyboard 300 env GROUP=gate ONLY=keyboard "$bun" "$here/accept-ccx.mjs" "$url" "$out/gate" en
run upgrade 600 "$bun" "$here/upgrade.mjs" "$FIRST" "$SECOND" "$out/upgrade" en,de
for turn in 1 2 3; do run work-$turn 600 "$bun" "$here/work.mjs" "$url" "$out/work-$turn" en,de; done
run race-en 600 "$bun" "$here/race.mjs" "$url" 3 en fixed
run race-de 300 "$bun" "$here/race.mjs" "$url" 1 de fixed
run sw 300 "$bun" "$here/serviceworkerless.mjs" "$url" "$out/sw" en,de
echo "[gate] done"
