#!/bin/bash
# 🛰️ The one fleet request of the store and runtime changes from store-combined, retried until a worker takes it: sh run.sh <check|test> [filter]. Never g1-m02.
cd /Users/ueli/Documents/semio || exit 1
T="$(cd "$(dirname "$0")" && pwd)"; action="$1"; C="$T/../🗑️generated/store-fleet"; mkdir -p "$C"; log="$C/combined-$action.log"
packages="${PACKAGES:-semio-plugin}"
selection=(--lib); [ -n "${2:-}" ] && selection+=("--filter=$2")
fresh() { python3 -c 'import json,time,sys; sys.exit(time.time()*1000-json.load(open(".cache/f/replica-cut.json"))["wallMs"]>8000)' 2>/dev/null; }
while :; do for worker in g1-m13 g1-m11 g1-m07 g1-m05 g1-m03 g1-m01 g1-m21 g1-m04 g1-m06 g1-m08 g1-m09 g1-m10 g1-m12 g1-m14 g1-m15 g1-m16 g1-m17 g1-m18; do
  [ -e "$T/stop" ] && exit 76
  for wait in $(seq 30); do fresh && break; sleep 1; done
  echo "== $(date +%H:%M:%S) $worker $action $packages" > "$log"
  perl -e 'alarm 3600; exec @ARGV' repo fleet run --on="$worker" --seconds=3400 --language=en cargo carried --source=.cache/native-mcp/store-combined --action="$action" --configuration=prototype --memory=3072 --packages="$packages" "${selection[@]}" . >> "$log" 2>&1; code=$?
  echo "== $(date +%H:%M:%S) exit $code" >> "$log"
  if [ $code -ne 0 ] && ! grep -qE '^error(\[E[0-9]+\])?:|error: could not compile|test result:|panicked at' "$log"; then echo "$(date +%H:%M) $worker $(grep -ho 'declined.*' "$log" | head -1 | cut -c1-160)" >> "$C/combined-attempts.log"; sleep 5; continue; fi
  echo "$(date +%H:%M:%S) $action $worker exit $code"; exit $code
done; [ "$(date +%H%M)" -ge 2330 ] && [ "$(date +%H%M)" -lt 2359 ] && { echo "no worker took $action by 23:30"; exit 75; }; done
