#!/usr/bin/env bash
# Usage: run-suite-mac.sh <results-name> [modules-file]; runs every unittest module one by one (macOS, native env), appends "exit seconds module" lines. Run through `repo capacity run`.
set -u
T="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RES="$T/🗑️generated/$1.txt"; LIST="${2:-$T/tests-final/modules.txt}"; : > "$RES"
while IFS= read -r module; do
  module="${module%$'\r'}"; [ -z "$module" ] && continue
  start=$(date +%s)
  RUN_NAME="suite" TAIL=0 bash "$T/run-mac.sh" "$module" > /dev/null 2>&1; code=$?
  echo "$code $(( $(date +%s) - start ))s $module" >> "$RES"
  cp "$T/🗑️generated/tests-suite/last.log" "$T/🗑️generated/tests-suite/$(echo "$module" | md5 -q).log" 2>/dev/null
done < "$LIST"
