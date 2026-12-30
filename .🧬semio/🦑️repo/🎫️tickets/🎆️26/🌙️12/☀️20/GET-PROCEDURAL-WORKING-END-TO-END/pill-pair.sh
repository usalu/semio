#!/bin/bash
# 👯️ Single 2D drags until the wanted outcome: pill-pair.sh <site> <name> <first number> <tries> <drewAfterDrag true|false>; stops above 2.7 GB of swap.
T="$(cd "$(dirname "$0")" && pwd)"; cd "$T" || exit 1
for ((i = $3; i < $3 + $4; i++)); do
  ./gate.sh >&2 || exit 3; used=$(sysctl -n vm.swapusage | sed -E 's/.*used = ([0-9]+).*/\1/')
  out="$T/🗑️generated/$2-$i.jsonl"
  bash matrix-run.sh "$1" pill-trace.mjs "$out" --drag --seconds=30 ${PILL_EXTRA:-} > /dev/null 2> "🗑️generated/graft/pill.err"
  drew=$(head -1 "$out" | grep -o '"drewAfterDrag":[a-z]*' | cut -d: -f2)
  echo "$2-$i drew=$drew pill=$(head -1 "$out" | grep -o '"lastPill":[^,]*') swap=$used"
  [ "$drew" = "$5" ] && exit 0
done
