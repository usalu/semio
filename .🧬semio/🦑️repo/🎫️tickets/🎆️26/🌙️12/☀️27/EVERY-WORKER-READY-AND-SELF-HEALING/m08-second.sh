#!/bin/zsh
export SEMIO_REPO_SELF_REINSTALL=off
# m08, second part: its likely own files in two halves at once, then the third part (older tickets and the rest of the tree). Reads the worker only.
T="${0:A:h}"; cd /Users/ueli/Documents/semio || exit 2; S="$HOME/.local/share/semio"; C=('.🧬semio/🦑️repo/⚡️cache' '.🧬semio/🎓️teaching/⚡️cache')
half() { o="$S/m08-unpublished-part-b$1-2026-12-29"; mkdir -p "$o"; LOCK=b$1 SMALL_FIRST=1 ORDER=0,1,2 WALK="$S/m08b$1.json" python3 -I "$T/worker-unpublished-side-by-side.py" g1-m08 "" "$o" > "$o/whole.log" 2>&1; rc=$?; echo "$(date +%T) m08 b$1 own exit $rc $(tail -1 "$o/whole.log" | cut -c1-250)"; }
half 0 & half 1 & wait; echo "$(date +%T) m08 b both halves through"; python3 -I "$T/unsealed-export.py" m08 | head -1
a="$S/m08-listing-c-2026-12-29"; o="$S/m08-unpublished-part-c-2026-12-29"; mkdir -p "$o"
LOCK=c LIST_ONLY=1 python3 -I "$T/worker-unpublished-side-by-side.py" g1-m08 "" "$a" $C >> "$a/whole.log" 2>&1; echo "$(date +%T) m08 c listing exit $? $(tail -1 "$a/whole.log" | cut -c1-150)"
cp "$a/walk-whole.json" "$S/m08c-fresh.json"; SINCE_MS=$(python3 -I -c "import time;print(int(time.mktime((2026,12,20,0,0,0,0,0,-1))*1000))") python3 -I "$T/likely-own.py" m08 m08-unpublished-likely-own-2026-12-29 "$S/m08c-fresh.json" c && python3 -I "$T/own-sent.py" m08 m08c | head -3
LOCK=c SMALL_FIRST=1 ORDER=0,1,2 WALK="$S/m08c-likely-own.json" python3 -I "$T/worker-unpublished-side-by-side.py" g1-m08 "" "$o" > "$o/whole.log" 2>&1; echo "$(date +%T) m08 c own exit $? $(tail -1 "$o/whole.log" | cut -c1-250)"; python3 -I "$T/unsealed-export.py" m08 | head -1; echo "$(date +%T) m08 all parts through"
