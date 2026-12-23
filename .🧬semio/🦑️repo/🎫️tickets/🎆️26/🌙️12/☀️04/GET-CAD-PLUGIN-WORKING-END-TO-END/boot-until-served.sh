#!/usr/bin/env bash
# 🔁️ Runs the CAD boot and repeats it while the only reason to stop is a memory shortage of this machine; every other failure ends the loop.
HERE="$(cd "$(dirname "$0")" && pwd)"
for attempt in $(seq 1 "${ATTEMPTS:-20}"); do
  bash "$HERE/boot-cad-from-overlay.sh" serve; status=$?
  echo "attempt $attempt exit $status"
  log="$(ls -t "$HERE"/*generated/boot-*.log | head -1)"
  LC_ALL=C grep -aqE 'FAILED: .*MB available, pressure|the host warden cancelled' "$log" || exit "$status"
  echo "memory shortage, waiting"
  sleep 60
done
