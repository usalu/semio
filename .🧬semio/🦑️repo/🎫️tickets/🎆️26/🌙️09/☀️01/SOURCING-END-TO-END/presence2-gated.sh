#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
log="$1"; shift
while true; do
  [ "$(pgrep -f '^[^ ]*/bin/(cargo build|rustc) .*wasm32-wasip2' | wc -l)" -eq 0 ] && [ "$(memory_pressure | tail -1 | grep -o '[0-9]*%' | tr -d %)" -ge 30 ] && break
  sleep 5
done
"$T/presence2-run.sh" "$@" > "$log" 2>&1
echo "[gated-done] exit=$?" >> "$log"
