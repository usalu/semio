#!/bin/bash
# 🛰️ Read-only `cargo check` of one published crate folder on named workers: sh fleet-check.sh <label> <folder> <worker>… [-- flags]. Waits for a live replica cut of this machine (valid 30 s, missed during long publish passes) before each launch and goes to the next worker when one cannot take it. Log: 🗑️generated/live-tree/checks/<label>.log, results: checks/results.txt
cd /Users/ueli/Documents/semio || exit 1
T="$(dirname "$0")"; label="$1"; folder="$2"; shift 2; workers=(); flags=(--lib)
while [ $# -gt 0 ]; do [ "$1" = -- ] && { shift; flags=("$@"); break; }; workers+=("$1"); shift; done
C="$T/🗑️generated/live-tree/checks"; mkdir -p "$C"; log="$C/$label.log"; : > "$log"
fresh() { python3 -c 'import json,time,sys; sys.exit(time.time()*1000-json.load(open(".cache/f/replica-cut.json"))["wallMs"]>8000)' 2>/dev/null; }
code=1
for round in $(seq 40); do for worker in "${workers[@]}"; do
  until fresh; do sleep 1; done
  start=$(wc -l < "$log"); echo "== $(date +%H:%M:%S) $worker $folder ${flags[*]}" >> "$log"
  repo fleet run --on "$worker" --seconds=3400 --language=en cargo check "${flags[@]}" -- "$folder" >> "$log" 2>&1; code=$?
  echo "== $(date +%H:%M:%S) exit $code" >> "$log"
  tail -n +"$((start + 1))" "$log" | grep -qE 'no live replica cut|no ready checkout candidate|has no registration|no worker could take|does not hold the revision|"code": "(unavailable|busy|no-cut|behind|no-headroom|not-ready|infrastructure)|cannot take|infrastructure failed' && { sleep 2; continue; }
  echo "$(date +%H:%M:%S) $label $worker exit $code" >> "$C/results.txt"; exit $code
done; done
echo "$(date +%H:%M:%S) $label no worker exit $code" >> "$C/results.txt"; exit $code
