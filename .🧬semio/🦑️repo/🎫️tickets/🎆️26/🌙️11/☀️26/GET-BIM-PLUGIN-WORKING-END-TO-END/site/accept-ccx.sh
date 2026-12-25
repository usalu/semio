#!/bin/sh
# ✅️ The acceptance of the `ccx` version in three groups, each run alone with GROUP=gate|features|values and all three in that order without it. The gate decides whether the version may go to the user.
# usage from the repository root: FIRST=<published deploy folder> SECOND=<new deploy folder> sh accept-ccx.sh <url> <folder for pictures>; exit 1 names every failed script.
url=${1:?url} out=${2:?folder}; here=$(cd "$(dirname "$0")" && pwd); bun=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1); failed=""
mkdir -p "$out"
run() { name=$1; shift; echo "[accept-ccx] $name $(date +%H:%M:%S)"; "$@" || failed="$failed $name"; }
upgrade() { if [ -n "$FIRST" ] && [ -n "$SECOND" ]; then run "upgrade-$1" "$bun" "$here/upgrade.mjs" "$FIRST" "$SECOND" "$out/upgrade-$1" "$1"; else failed="$failed upgrade-$1(FIRST-and-SECOND-not-set)"; fi; }
gate() {
  run wall-in-3d "$bun" "$here/wall3d.mjs" "$url" "$out/wall3d"
  run typed-entry "$bun" "$here/typed-entry.mjs" "$url" "$out/typed-entry" en,de
  run first-visit "$bun" "$here/first-visit.mjs" "$url" "$out/first-visit" 2
  run placement-and-keyboard env GROUP=gate "$bun" "$here/accept-ccx.mjs" "$url" "$out/gate" en
  upgrade en
  run work "$bun" "$here/work.mjs" "$url" "$out/work" en,de
  run race-en "$bun" "$here/race.mjs" "$url" 3 en fixed
}
features() {
  run race-de "$bun" "$here/race.mjs" "$url" 1 de fixed
  upgrade de
  run features env GROUP=features "$bun" "$here/accept-ccx.mjs" "$url" "$out/features"
}
values() { run values env GROUP=values "$bun" "$here/accept-ccx.mjs" "$url" "$out/values"; }
export COMPONENT=${COMPONENT:-ccx}
case "$COMPONENT" in ccx) ;; 1223f) [ "$GROUP" = gate ] || { echo "COMPONENT=1223f is judged by GROUP=gate alone" >&2; exit 2; } ;; *) echo "COMPONENT is ccx or 1223f" >&2; exit 2 ;; esac
echo "[accept-ccx] judging component $COMPONENT"
case "${GROUP:-all}" in
  gate) gate ;;
  features) features ;;
  values) values ;;
  all) gate; features; values ;;
  *) echo "GROUP is gate, features or values" >&2; exit 2 ;;
esac
if [ -n "$failed" ]; then echo "[accept-ccx] failed:$failed"; else echo "[accept-ccx] all scripts passed"; fi
[ -z "$failed" ]
