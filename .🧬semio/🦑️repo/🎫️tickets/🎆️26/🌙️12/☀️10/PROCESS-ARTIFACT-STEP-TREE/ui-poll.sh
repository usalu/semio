#!/bin/sh
# polls repo cargo check on the editor until the source boundary no longer fails; log in 🗑️generated
T="$1"; n=5
while :; do
  repo capacity run --memory=7000 -- repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-process-process3d-editor --lib > "$T/🗑️generated/ui-poll.log" 2>&1
  grep -q "exceeds its source boundary" "$T/🗑️generated/ui-poll.log" || break
  sleep 5
done
echo done > "$T/🗑️generated/ui-poll.done"
