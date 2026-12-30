#!/bin/zsh
export SEMIO_REPO_SELF_REINSTALL=off
# What changed on one worker since the last pass, from known folder names: listing, likely own edits without what the machine sent itself, copy. Reads the worker only. Usage: fresh-pass-2.sh <m08> <day in December> <mark of this pass> <finished listing to take the folder names from>…
T="${0:A:h}"; cd /Users/ueli/Documents/semio || exit 2; S="$HOME/.local/share/semio"; m=$1; day=$2; x=$3; shift 3
while pgrep -f "side-by-side.py g1-$m " >/dev/null; do sleep 5; done
a="$m-listing-$x"; o="$S/$m-unpublished-$x"; mkdir -p "$S/$a" "$o" "$S/$m-unpublished-likely-own-2026-12-29"; q="$S/$m-unpublished-likely-own-2026-12-29/manifest.tsv"; [ -f "$q" ] || printf 'path\tsha256\tbytes\tmtime_ms\tsha256_live\tclass\tstate\n' > "$q"
python3 -I "$T/seed-listing.py" "$a" $@
LIST_ONLY=1 python3 -I "$T/worker-unpublished-side-by-side.py" g1-$m "" "$S/$a" '.🧬semio/🦑️repo/⚡️cache' '.🧬semio/🎓️teaching/⚡️cache' >> "$S/$a/whole.log" 2>&1; rc=$?; echo "$(date +%T) $m $x listing exit $rc $(tail -1 "$S/$a/whole.log" | cut -c1-160)"; [ $rc -eq 0 ] || exit 1
python3 -I "$T/skip-known.py" $m "$S/$a/walk-whole.json" "$S/$m$x-fresh.json" && SINCE_MS=$(python3 -I -c "import sys,time;print(int(time.mktime((2026,12,int(sys.argv[1]),0,0,0,0,0,-1))*1000))" $day) python3 -I "$T/likely-own.py" $m $m-unpublished-likely-own-2026-12-29 "$S/$m$x-fresh.json" $x && python3 -I "$T/own-sent.py" $m $m$x | head -4 || exit 1
python3 -I "$T/fast-save.py" $m "$m-unpublished-$x" 1 "$m$x-likely-own.json" > "$o/whole.log" 2>&1; echo "$(date +%T) $m $x own exit $? $(tail -1 "$o/whole.log" | cut -c1-200)"; python3 -I "$T/unsealed-export.py" $m | head -1
