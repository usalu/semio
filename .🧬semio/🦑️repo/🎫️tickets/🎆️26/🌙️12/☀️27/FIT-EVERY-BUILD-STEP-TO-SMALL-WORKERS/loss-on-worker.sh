#!/bin/sh
# 📉️ loss-on-worker.sh <origin>: the loss test once on ONE named worker, through fast-landings' tool. Allowed on 29 December by the main session and by fast-landings for exactly g1-m10 and g1-m21, one after the other, only after their GO. Asks again at most four times, and only when nothing ran (exit 75).
case "$1" in g1-m10|g1-m21) ;; *) echo "only g1-m10 and g1-m21"; exit 2;; esac
D="$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27"; T="$D/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; o="$T/🗑️generated/loss-$1.log"
grep -q "^RESULT-SEEN" "$o" 2>/dev/null && { echo "already ran on $1"; exit 2; }
n=0; while [ $n -lt 4 ]; do n=$((n+1)); echo "== try $n $(date +%H:%M:%S)" >> "$o"
WORKER_ONLY_TRIAL=1 WORKER_ONLY_ORIGIN="$1" WORKER_ONLY_SHOW=1 WORKER_ONLY_QUEUE_SECONDS=240 sh "$D/FAST-LANDINGS-AND-TESTS/worker-only.sh" test event-loss-CHECK-ONLY-stage '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/📉️event-loss/🟦️.ts' >> "$o" 2>&1; c=$?
echo "== exit $c $(date +%H:%M:%S)" >> "$o"; [ $c -eq 75 ] || break; [ $n -lt 4 ] && sleep 60; done
grep -q "EVENT-LOSS" "$o" && echo "RESULT-SEEN" >> "$o"; grep -E "EXECUTING|RESULT|EVENT-LOSS|FULL-COMPARISON|^== |refus" "$o" | cut -c1-1000; exit $c
