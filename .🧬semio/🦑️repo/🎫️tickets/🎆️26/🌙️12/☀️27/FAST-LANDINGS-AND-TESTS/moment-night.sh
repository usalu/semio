#!/bin/sh
# 🌙️ The whole proof of `promotion-survives-an-edit-stage`, one step after the other, each in the one hub slot; waits while the hub is loaded: swap 9 GB, load 40, 35 GiB of disk free; from 21:00 (main session, 17:00) swap 11 GB and 32 GiB. A step is stopped above 12.5 GB of swap. Usage: sh moment-night.sh [first step]
D="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS"; G="$D/🗑️generated"; B=$(ls -t "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
swap() { sysctl -n vm.swapusage | sed 's/.*used = \([0-9]*\).*/\1/'; }
late() { h=$(date +%H%M); [ "$h" -ge 2100 ] || [ "$h" -lt 0730 ]; }
calm() { while :; do if late; then most=11000 least=32; else most=9000 least=35; fi
 [ "$(swap)" -le $most ] && [ "$(sysctl -n vm.loadavg | awk '{print int($2)}')" -lt 40 ] && [ "$(df -k /System/Volumes/Data | tail -1 | awk '{print int($4/1048576)}')" -ge $least ] && return; sleep 120; done; }
guarded() { "$@" & step=$!; while kill -0 $step 2>/dev/null; do if [ "$(swap)" -gt ${STOP_ABOVE:-12500} ]; then echo "STOPPED $(date +%T): swap above the limit"; while kill -0 $step 2>/dev/null; do pkill -TERM -P $step; sleep 2; done; wait $step; return 99; fi; sleep 5; done; wait $step; }
while [ -n "$NOT_BEFORE" ] && [ "$(date +%H%M)" -lt "$NOT_BEFORE" ] && [ "$(date +%H%M)" -gt 0800 ]; do sleep 60; done; calm
python3 -I "$D/moment-proof-scripts.py" || exit 1
for i in 1 m 2 3 4 5; do [ -n "$1" ] && [ -z "$on" ] && [ "$i" != "$1" ] && continue; on=1; calm; echo "== $i $(date +%T)"
 if [ "$i" = m ]; then export ONE_SLOT_RANK=1; guarded python3 -I "$D/one-slot.py" python3 -I "$D/moment-measure.py" "$D/moment-measured.jsonl"
 else export ONE_SLOT_RANK=1; guarded python3 -I "$D/one-slot.py" sh "$G/moment-$i.sh" > "$G/moment-$i.log" 2>&1; echo "exit $?"; python3 -I "$D/read-run.py" "$G/moment-$i.log"; grep -E "^\[overlay-check\] (at|live|PROVEN|NOT)" "$G/moment-$i.log" | cut -c1-200; fi; done; echo "NIGHT DONE $(date +%T)"
