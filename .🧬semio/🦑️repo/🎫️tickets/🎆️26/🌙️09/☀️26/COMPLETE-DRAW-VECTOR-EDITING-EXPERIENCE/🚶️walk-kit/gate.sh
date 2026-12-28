#!/bin/zsh
# usage: gate.sh <origin> <source tree> <out folder> [en|de] [gate…] — the scripted part of 🏁️release-conditions.md, one browser at a time.
kit="${0:A:h}"
export ORIGIN=$1 SEMIO_RELEASE_SOURCE=$2
out=${3:A} locale=${4:-en}; shift 4 2>/dev/null || shift $#
[[ -n $ORIGIN && -n $SEMIO_RELEASE_SOURCE && -n $out ]] || { print -u2 "usage: gate.sh <origin> <source tree> <out folder> [en|de] [gate…]"; exit 2 }
mkdir -p "$out"
probe() {
  local name=$1 script=$2; shift 2
  print "== $name"
  env "$@" PROBE_BUDGET=${PROBE_BUDGET:-5400000} DEADLINE=${DEADLINE:-5500} "$kit/run-direct.sh" $name probe --probe "$kit/probes/$script.mjs" --bare --locale $locale --out "$out/$name" > "$out/$name.log" 2>&1
  print "exit $? — $(grep -E 'RESULT|STOPPED|FAIL' "$out/$name.log" | tail -3)"
}
journeys() {
  print "== $1"
  "$kit/run-direct.sh" $1 $2 --locale $locale > "$out/$1.log" 2>&1
  print "exit $? — $(tail -2 "$out/$1.log")"
}
for gate in ${@:-1 2 3 4 5 6 7}; do
  case $gate in
    1) probe gate1-strokes strokes WALK_SW=block TARGETS=100,250,500 MOVES=400,800 ;;
    2) probe gate2-large large-work ; probe gate2-long-stroke strokes WALK_SW=block TARGETS=3 MOVES=2000 ;;
    3) probe gate3-picture imports WAY=picture ;;
    4) for way in dxf pdf open nested; do probe gate4-$way imports WAY=$way; done ;;
    5) probe gate5-typing typing ; probe gate5-text text ;;
    6) probe gate6-tools tool-stays ; probe gate6-group group ; probe gate6-resize resize-handle ;;
    7) probe gate7-newdoc newdoc WALK_SETTLE_MS=0 ; probe gate7-switch losses WAY=switch ;;
  esac
done
print "not scripted: gate 2 (1,000 / 10,000 layers: speed.sh on a quiet machine; 65 nested groups by eye), gate 3 (photos of 2–5 MB after reload), gate 8 (every row of ✅️acceptance.md, then free.mjs)"
