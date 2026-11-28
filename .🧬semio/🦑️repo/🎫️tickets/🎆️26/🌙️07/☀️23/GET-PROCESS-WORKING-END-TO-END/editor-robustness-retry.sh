#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; G=$T/🗑️generated
for attempt in 1 2 3 4 5 6; do
  rm -f $G/editor-robustness.done
  "$T/editor-robustness-run.sh" "$@"
  if grep -q "signal: 15, SIGTERM" $G/editor-robustness-out.txt; then echo "attempt $attempt SIGTERM-killed, retry" >> $G/editor-robustness-attempts.txt; sleep 30; else echo "attempt $attempt final: $(cat $G/editor-robustness.done)" >> $G/editor-robustness-attempts.txt; break; fi
done
