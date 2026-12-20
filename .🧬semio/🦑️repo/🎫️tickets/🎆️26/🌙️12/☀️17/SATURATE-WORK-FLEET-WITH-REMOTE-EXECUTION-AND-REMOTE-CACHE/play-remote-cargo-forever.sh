#!/bin/bash
# ♻️ Keeps play-remote-cargo.sh running until every pass has returned its .wasm files: refreshes the locks, starts the driver for the passes without output, and starts it again when it ends while work remains (at most 24 h).
cd "$(git rev-parse --show-toplevel)" || exit 2
TICKET="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; N="$TICKET/🗑️generated/play-native"; OUT="$TICKET/🗑️generated/remote-cargo"
ALL="w-puzzle p-10 p-11 p-12 p-13 p-14 p-15 p-16 p-17 p-18 p-19 p-20 p-21 p-22 p-23 p-24 p-25 p-26 p-27 p-hub1 p-hub2"
remaining() { local out=""; for p in $ALL; do d="$N/$p/t/wasm32-wasip2/release"; [ "$p" = w-puzzle ] && d="$N/m/w-puzzle/t/wasm32-unknown-unknown/release"; [ -n "$(find "$d" -name '*.wasm' 2>/dev/null | head -1)" ] || out="$out $p"; done; echo $out; }
end=$(( $(date +%s) + 86400 ))
while [ $(date +%s) -lt $end ]; do
  todo=$(remaining); [ -z "$todo" ] && { echo "all passes returned $(date -u +%FT%TZ)" >> "$OUT/forever.log"; exit 0; }
  echo "round $(date -u +%FT%TZ) todo:$todo" >> "$OUT/forever.log"
  rm -f "$OUT/locks.txt"; "$TICKET/play-refresh-locks.sh"
  rm -rf "$OUT/claims" "$OUT/cool"
  "$TICKET/play-remote-cargo.sh" --parallel 12 $todo >> "$OUT/driver-forever.out" 2>&1
  sleep 60
done
