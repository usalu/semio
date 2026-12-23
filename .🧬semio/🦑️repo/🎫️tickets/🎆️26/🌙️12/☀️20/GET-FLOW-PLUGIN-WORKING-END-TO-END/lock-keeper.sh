#!/bin/sh
# 🔁️ Keeps the three Flow Cargo.lock files in step with the manifests while a cargo check waits in the queue: a check that waited for hours ends at once with "--locked" when another author adds a dependency meanwhile; lock-keeper.sh [seconds]
here=$(cd "$(dirname "$0")" && pwd); cd /Users/ueli/Documents/semio || exit 2
while :; do
  for lock in "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.lock" "$here/ext-harness/Cargo.lock" "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.lock"; do
    out=$(nice -n 19 python3 -I "$here/lock-consistency.py" "$lock" --fix 2>&1)
    case "$out" in *"different 0") ;; *) printf '%s\n%s\n' "$(date '+%H:%M:%S')" "$out" ;; esac
  done
  sleep "${1:-120}"
done
