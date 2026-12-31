#!/bin/sh
# usage: gate-real-m17.sh ; the good and then the broken set on g1-m17, each through m17-sent.sh (first-free.py lifts the mark for at most 45 s; the sources are in the store, so the job arrives within about 10 s). `broken` starts only when `good` ended with 0. Start it only when live-is-whole has written that its glTF compile has ended there.
C="$(cd "$(dirname "$0")" && pwd)"; G="$C/🗑️generated"; K=semio-framework-pack-json-member-index,semio-framework-pack-json,semio-framework-pack-json-core
d() { python3 -c "import json;print(json.load(open('$G/gate-real-prepared.json'))['sources']['$1']['digest'])"; }
s=$(date +%s); sh "$C/m17-sent.sh" gate-good "🧰️framework" $K lib "$(d good)"; r=$?; echo "$(date +%T) good EXIT $r after $(($(date +%s)-s)) s"; [ $r = 0 ] || exit $r
s=$(date +%s); sh "$C/m17-sent.sh" gate-broken "🧰️framework" $K lib "$(d broken)"; r=$?; echo "$(date +%T) broken EXIT $r after $(($(date +%s)-s)) s"; grep -aE '^error|^ *--> |E0308' "$G/gate-broken-check.log" | head -8
