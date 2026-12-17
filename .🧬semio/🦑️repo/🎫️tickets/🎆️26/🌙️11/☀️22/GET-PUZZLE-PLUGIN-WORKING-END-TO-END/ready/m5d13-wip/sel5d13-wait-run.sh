#!/usr/bin/env bash
# Waits until at most the official build runs besides the interactive service and no browser bindings are generated, then runs the check once. Usage: sel5d13-wait-run.sh <log> <pkg>
here=$(dirname "$(realpath "$0")")
gen=$(realpath "$here/..")
for i in $(seq 1 120); do
  others=$(repo capacity status 2>&1 | grep -E "^\[capacity\]   running" | grep -vc "interactive-service")
  bind=$(tail -c 3000 "$gen/off13b-build.log" 2>/dev/null | grep -c "wasm-bindgen\|Generating browser bindings")
  if [ "$others" -le 1 ] && [ "$bind" -eq 0 ]; then
    "$here/sel5d13-check.sh" "$1" "$2"; exit $?
  fi
  sleep 30
done
echo "check exit 75: never admitted" > "$1"; exit 75
