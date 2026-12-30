#!/bin/zsh
export SEMIO_REPO_SELF_REINSTALL=off
# m08 first: three part listings from known folder names, two at a time, and after each part its likely own edits. Reads the worker only.
T="${0:A:h}"; cd /Users/ueli/Documents/semio || exit 2; S="$HOME/.local/share/semio"; C=('.🧬semio/🦑️repo/⚡️cache' '.🧬semio/🎓️teaching/⚡️cache')
part() { k=$1; a="$S/m08-listing-$k-2026-12-29"; o="$S/m08-unpublished-part-$k-2026-12-29"; mkdir -p "$o"
 LOCK=$k LIST_ONLY=1 python3 -I "$T/worker-unpublished-side-by-side.py" g1-m08 "" "$a" $C >> "$a/whole.log" 2>&1; rc=$?; echo "$(date +%T) m08 $k listing exit $rc $(tail -1 "$a/whole.log" | cut -c1-150)"; [ $rc -eq 0 ] || return 1
 cp "$a/walk-whole.json" "$S/m08$k-fresh.json"; SINCE_MS=$2 python3 -I "$T/likely-own.py" m08 m08-unpublished-likely-own-2026-12-29 "$S/m08$k-fresh.json" "$k" || return 1
 LOCK=$k SMALL_FIRST=1 ORDER=0,1,2 WALK="$S/m08$k-likely-own.json" python3 -I "$T/worker-unpublished-side-by-side.py" g1-m08 "" "$o" > "$o/whole.log" 2>&1; rc=$?; echo "$(date +%T) m08 $k own exit $rc $(tail -1 "$o/whole.log" | cut -c1-250)"; python3 -I "$T/unsealed-export.py" m08 | head -1; }
R=$(python3 -I -c "import time;print(int(time.mktime((2026,12,20,0,0,0,0,0,-1))*1000))")
part a $R & part b $R & wait; part c $R; echo "$(date +%T) m08 all parts through"
