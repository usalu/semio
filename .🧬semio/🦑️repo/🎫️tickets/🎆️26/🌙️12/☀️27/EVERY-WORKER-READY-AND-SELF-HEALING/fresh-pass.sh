#!/bin/zsh
export SEMIO_REPO_SELF_REINSTALL=off
# What changed on one worker since the last pass: a new listing, then only its likely own edits, smallest first. The rest (older versions the fleet has) waits. Reads the worker only. Usage: fresh-pass.sh <m02> <day in December since when it does not send>
T="${0:A:h}"; cd /Users/ueli/Documents/semio || exit 2; S="$HOME/.local/share/semio"; m=$1
while pgrep -f "side-by-side.py g1-$m " >/dev/null; do sleep 5; done
a="$S/$m-listing-2026-12-29"; o="$S/$m-unpublished-fresh-2026-12-29"; mkdir -p "$a" "$o"
LIST_ONLY=1 nice -n 5 python3 -I "$T/worker-unpublished-side-by-side.py" g1-$m "" "$a" '.🧬semio/🦑️repo/⚡️cache' '.🧬semio/🎓️teaching/⚡️cache' > "$a/whole.log" 2>&1; echo "$(date +%T) $m listing exit $? $(tail -1 "$a/whole.log" | cut -c1-200)"
python3 -I "$T/skip-known.py" $m "$a/walk-whole.json" "$S/$m-fresh.json" && SINCE_MS=$(python3 -I -c "import sys,time;print(int(time.mktime((2026,12,int(sys.argv[1]),0,0,0,0,0,-1))*1000))" $2) python3 -I "$T/likely-own.py" $m "$m-unpublished-likely-own-2026-12-29" "$S/$m-fresh.json" && python3 -I "$T/split-bursts.py" $m || exit 1
SMALL_FIRST=1 ORDER=0,1,2 WALK="$S/$m-likely-own.json" nice -n 5 python3 -I "$T/worker-unpublished-side-by-side.py" g1-$m "" "$o" > "$o/whole.log" 2>&1; echo "$(date +%T) $m fresh own exit $? $(tail -1 "$o/whole.log" | cut -c1-260)"; python3 -I "$T/unsealed-export.py" $m
