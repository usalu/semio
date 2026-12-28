#!/bin/zsh
# usage: basics-until.sh <epoch> <out folder> <locale> <area…> — walks the blocks through the capacity gate and ends each walk at the epoch.
kit="${0:A:h}"
stop=$1 out=$2 locale=$3; shift 3
cd /Users/ueli/Documents/semio
export ORIGIN="${ORIGIN:-http://localhost:6087}" OUT="$out" SEMIO_RELEASE_SOURCE="${SEMIO_RELEASE_SOURCE:-/private/tmp/claude-501/s/246139639898/scratchpad/src-e11}"
mkdir -p "$out"
for area in "$@"; do
  (( $(date +%s) < stop )) || break
  repo capacity run --memory=1536 -- zsh -c 'left=$(( $1 - $(date +%s) )); (( left > 30 )) || exit 0; DEADLINE=$left exec zsh "$2" "$3" "$4"' _ $stop "$kit/basics-block.sh" $area $locale > "$out/$locale-$area-night.log" 2>&1
  print "== $area exit $?"
  grep "^\[accept\]" "$out/$locale-$area-night.log" | grep -v " pass " | cut -c1-260
  print "pass $(grep -c '^\[accept\].* pass ' "$out/$locale-$area-night.log")"
done
