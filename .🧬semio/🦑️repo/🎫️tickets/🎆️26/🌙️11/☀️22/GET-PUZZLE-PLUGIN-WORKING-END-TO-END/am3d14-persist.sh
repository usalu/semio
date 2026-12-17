#!/usr/bin/env bash
# Retries the runner while the repo tool itself is broken by concurrent edits. Usage: am3d14-persist.sh <log> <mb> <cargo args...>
T=$(cd "$(dirname "$0")" && pwd); log=$1; shift
for n in $(seq 1 40); do
  "$T/am3d14-run.sh" "$log" "$@"
  if grep -aq "^error: Cannot find module\|^SyntaxError\|ended with exit code 1: output" "$log" && ! grep -aq "test result\|^error\[E" "$log"; then sleep 180; continue; fi
  break
done
