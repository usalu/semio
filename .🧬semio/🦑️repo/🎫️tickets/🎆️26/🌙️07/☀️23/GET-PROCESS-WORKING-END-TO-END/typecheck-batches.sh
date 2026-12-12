#!/bin/sh
# Input of the ticket: typechecks every conversion batch one after the other (the capacity gate admits one at a time), each result in 🗑️generated/pinpy-typecheck-NN.txt.
cd "$(dirname "$0")/../../../../../../.." || exit 1
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/🗑️generated"
for n in $(seq -f %02g "${1:-0}" "${2:-21}"); do
  list="$G/pinned-python-batch-$n.txt"
  [ -f "$list" ] || continue
  files=$(while IFS= read -r f; do [ -f "$f" ] && printf '%s\n' "$f"; done < "$list")
  [ -n "$files" ] || continue
  printf '%s\n' "$files" | xargs repo typecheck --local --lang=en > "$G/pinpy-typecheck-$n.txt" 2>&1
  echo "exit $?" >> "$G/pinpy-typecheck-$n.txt"
done
echo done > "$G/pinpy-typecheck.done"
