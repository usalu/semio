#!/bin/zsh
# Runs the native coverage-gap targets one at a time; logs go to the ticket's generated folder.
cd "$(dirname "$0")/../../../../../../.." || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
for target in "$@"; do
  repo capacity run --memory=4096 -- repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-process-process3d-editor --test "$target" > "$T/🗑️generated/gaps-$target.txt" 2>&1
  echo "exit $?" >> "$T/🗑️generated/gaps-$target.txt"
done
