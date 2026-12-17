#!/usr/bin/env bash
# 🔁 Run one ticket build script under a capacity grant, retrying preemption (exit 75) and transient infrastructure failures caused by concurrent edits of the shared worktree.
# Usage: claude-build-retry.sh <log> <memory-mb> <script> [args...]; memory 0 runs a script that reserves its own capacity.
set -u
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
log=$1 memory=$2; shift 2
for attempt in $(seq 1 60); do
  mark=$( { [ -f "$log" ] && wc -l < "$log"; } | head -1 | tr -cd 0-9); mark=${mark:-0}
  echo "attempt r$attempt $(date)" >> "$log"
  if [ "$memory" -eq 0 ]; then python3 "$@" >> "$log" 2>&1; else repo capacity run --memory="$memory" -- python3 "$@" >> "$log" 2>&1; fi
  code=$?
  echo "attempt r$attempt exit $code"
  [ "$code" -eq 0 ] && exit 0
  tail -n +"$((mark + 1))" "$log" > "$log.attempt"
  if [ "$code" -eq 75 ] || [ "$code" -eq 137 ] || [ "$code" -eq 130 ] || grep -q -E "^(TypeError|SyntaxError|ReferenceError|error: Cannot find module)|No space left on device|cannot update the lock file|Signals.SIGTERM|exceeds the bound of its publication|sealed front door did not start|by the host memory warden|\(signal: (9|15), SIG|could not compile .* due to [0-9]+ previous error" "$log.attempt"; then
    rm -f "$log.attempt"; sleep 120; continue
  fi
  rm -f "$log.attempt"; exit "$code"
done
exit 1
