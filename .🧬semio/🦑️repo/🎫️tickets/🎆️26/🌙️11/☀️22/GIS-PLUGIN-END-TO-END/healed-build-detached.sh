#!/usr/bin/env bash
# 🔁️ healed-build-detached.sh <log> <script> [args…]: runs a ticket build script beside a watcher that copies files the fleet never delivered, retrying while a missing file is the only reason it fails.
set -u
here="$(cd "$(dirname "$0")" && pwd)"; log="$1"; shift
cd "$here/../../../../../../.." || exit 1
[ -f Cargo.toml ] || exit 1
python3 -I "$here/fleet-heal-missing.py" --watch > "$log.heal" 2>&1 &
trap 'kill $! 2>/dev/null' EXIT
for turn in $(seq 1 15); do
  "$here/$1" "$log" "${@:2}"
  grep -qE '^exit=0' "$log" && break
  grep -qE 'unresolved-module|failed to load manifest|whose manifest does not exist|No such file or directory|couldn.t read' "$log" || break
  cp "$log" "$log.failed"
  sleep 60
done
echo "finished turn=$turn $(tail -1 "$log")" >> "$log"
