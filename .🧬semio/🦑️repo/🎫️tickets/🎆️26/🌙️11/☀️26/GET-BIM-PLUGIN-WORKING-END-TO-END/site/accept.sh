#!/bin/sh
# ✅️ What every new version of the site has to pass before it is published: the visitor's workflow in EN and DE, and the drawing crashes survived. usage from the repository root: sh accept.sh <url> <folder for pictures>
url=${1:?url} out=${2:?folder}; here=$(cd "$(dirname "$0")" && pwd); bun=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
"$bun" "$here/work.mjs" "$url" "$out"; work=$?
"$bun" "$here/race.mjs" "$url" 2 en,de "${RACE:-fixed}"; race=$?
echo "[accept] work exit $work, crash law exit $race"; [ $work -eq 0 ] && [ $race -eq 0 ]
