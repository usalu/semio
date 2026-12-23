#!/bin/sh
# 🔁️ The one Rust runner of this ticket, started once by the coordinator: serves requests of rust-check.sh in rounds, so many agents share one Cargo process. rust-loop.sh <fleet|local>
here=$(cd "$(dirname "$0")" && pwd); box="$here/🗑️generated/rust"; mkdir -p "$box/requests"
mkdir "$box/loop.lock" 2>/dev/null || { echo "the loop is already running"; exit 1; }
trap 'rmdir "$box/loop.lock"' EXIT; trap 'exit 143' TERM INT
round=$(ls "$box" | sed -n 's/^round-\([0-9]*\)\.log$/\1/p' | sort -n | tail -1); round=${round:-0}
while :; do
  if [ -z "$(ls "$box/requests")" ]; then sleep 5; continue; fi
  round=$((round+1)); served=$(ls "$box/requests")
  echo "$round" > "$box/running"
  sh "$here/rust-run.sh" "${1:-fleet}" "round-$round" > "$box/round-$round.txt" 2>&1
  for request in $served; do echo "$round" > "$box/answer-$request"; rm -f "$box/requests/$request"; done
  rm -f "$box/running"
done
