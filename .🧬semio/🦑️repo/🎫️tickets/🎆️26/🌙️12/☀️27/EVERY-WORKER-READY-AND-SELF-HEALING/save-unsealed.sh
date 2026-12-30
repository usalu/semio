#!/bin/zsh
export SEMIO_REPO_SELF_REINSTALL=off
# Saves what a receive-only worker holds and no journal has: first from the finished listing of 28 December (files of the same size changed there since its last sending were never compared), then from a new listing. Reads the worker only. Usage: save-unsealed.sh <m06> <day of December it last sent>

T="${0:A:h}"; cd /Users/ueli/Documents/semio || exit 2; S="$HOME/.local/share/semio"; m=$1; R=$(python3 -I -c "import sys,time;print(int(time.mktime((2026,12,int(sys.argv[1]),0,0,0,0,0,-1))*1000))" $2)
C=('.🧬semio/🦑️repo/⚡️cache' '.🧬semio/🎓️teaching/⚡️cache')
old="$S/$m-unpublished-rest-2026-12-27/walk-whole.json"
if [ -f "$old" ]; then a="$S/$m-unpublished-from-old-listing-2026-12-29"; mkdir -p "$a"
 WALK="$old" ORDER=0 RECENT_MS=$R nice -n 10 python3 -I "$T/worker-unpublished-side-by-side.py" g1-$m "" "$a" $C > "$a/whole.log" 2>&1; echo "$(date +%T) $m old listing exit $? $(tail -1 "$a/whole.log" | cut -c1-300)"; fi
b="$S/$m-unpublished-rest-2026-12-29"; mkdir -p "$b"
ORDER=0 RECENT_MS=$R nice -n 10 python3 -I "$T/worker-unpublished-side-by-side.py" g1-$m "" "$b" $C > "$b/whole.log" 2>&1; echo "$(date +%T) $m new listing exit $? $(tail -1 "$b/whole.log" | cut -c1-300)"
