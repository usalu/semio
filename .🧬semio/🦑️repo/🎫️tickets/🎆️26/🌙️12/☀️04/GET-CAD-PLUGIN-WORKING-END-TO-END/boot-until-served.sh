#!/usr/bin/env bash
# 🔁️ Runs the CAD boot and repeats it while the only reason to stop is a memory shortage of this machine; a compile error or any other failure ends the loop.
HERE="$(cd "$(dirname "$0")" && pwd)"
short_of_memory() {
  LC_ALL=C grep -aqE '^error(\[E[0-9]+\]|: could not compile)' "$1" && return 1
  LC_ALL=C grep -aqE 'FAILED: .*(MB available, pressure|exit 137;|exit 143;)|the host warden cancelled|waiting for grant growth was cancelled' "$1"
}
if [ "${1:-}" = "--check" ]; then short_of_memory "$2" && echo repeat || echo stop; exit 0; fi
for attempt in $(seq 1 "${ATTEMPTS:-40}"); do
  bash "$HERE/boot-cad-from-overlay.sh" serve; status=$?
  echo "attempt $attempt exit $status"
  short_of_memory "$(ls -t "$HERE"/*generated/boot-*.log | head -1)" || exit "$status"
  echo "memory shortage, waiting"
  sleep 60
done
