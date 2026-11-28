#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; G=$T/🗑️generated
for attempt in 1 2 3 4 5 6; do
  rm -f $G/editor-a.done
  "$T/editor-a-run.sh" "$@"
  if grep -q "signal: 15, SIGTERM" $G/editor-a-out.txt; then echo "attempt $attempt SIGTERM, retry" >> $G/editor-a-attempts.txt; sleep 20; else echo "attempt $attempt final: $(cat $G/editor-a.done)" >> $G/editor-a-attempts.txt; break; fi
done
