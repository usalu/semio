#!/bin/bash
# 🛰️ One cargo action on semio-plugin from the clone, retried on other workers until one takes it: sh fleet.sh <check|test> [filter]. Never g1-m02.
cd /Users/ueli/Documents/semio || exit 1
T="$(cd "$(dirname "$0")" && pwd)"; action="$1"; filter="${2:-}"
C="$T/../🗑️generated/store-fleet"; mkdir -p "$C"; log="$C/${PACKAGES:-semio-plugin}-$action.log"
fresh() { python3 -c 'import json,time,sys; sys.exit(time.time()*1000-json.load(open(".cache/f/replica-cut.json"))["wallMs"]>8000)' 2>/dev/null; }
selection=(--lib); [ -n "$filter" ] && selection+=("--filter=$filter")
for round in $(seq 90); do for worker in g1-m13 g1-m11 g1-m07 g1-m05 g1-m03 g1-m01 g1-m21 g1-m04 g1-m06 g1-m08 g1-m09 g1-m10 g1-m12 g1-m14 g1-m15 g1-m16 g1-m17 g1-m18; do
  for wait in $(seq 30); do fresh && break; sleep 1; done
  echo "== $(date +%H:%M:%S) $worker $action" > "$log"
  perl -e 'alarm 3600; exec @ARGV' repo fleet run --on="$worker" --seconds=3400 --language=en cargo carried --source="${SOURCE:-.cache/native-mcp/store-src}" --action="$action" --configuration=prototype --memory=3072 --packages="${PACKAGES:-semio-plugin}" "${selection[@]}" . >> "$log" 2>&1; code=$?
  echo "== $(date +%H:%M:%S) exit $code" >> "$log"
  if [ $code -ne 0 ] && ! grep -qE '^error(\[E[0-9]+\])?:|error: could not compile|test result:|panicked at' "$log"; then sleep 15; continue; fi
  echo "$(date +%H:%M:%S) $action $worker exit $code"; exit $code
done; done
echo "no worker took $action"; exit 75
