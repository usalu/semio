#!/bin/sh
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
for attempt in 1 2 3 4 5 6; do
  repo cache gc --reclaim=12GiB > "$T/🗑️generated/nsj-gc.log" 2>&1
  repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-cli journal_tests > "$T/🗑️generated/nsj-cli-cargo.log" 2>&1
  code=$?
  if [ $code -eq 0 ] || ! grep -q "No space left" "$T/🗑️generated/nsj-cli-cargo.log"; then echo "exit $code attempt $attempt" >> "$T/🗑️generated/nsj-cli-cargo.log"; exit $code; fi
done
echo "exit 101 exhausted" >> "$T/🗑️generated/nsj-cli-cargo.log"
