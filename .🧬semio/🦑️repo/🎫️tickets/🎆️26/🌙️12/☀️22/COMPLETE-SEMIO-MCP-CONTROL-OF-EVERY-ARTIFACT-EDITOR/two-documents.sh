#!/bin/sh
# 🔬️ Runs two-documents.mjs and samples the gateway through the first and the second creation.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; N="$PWD/.cache/native-mcp"; G="$T/🗑️generated/measure/two"; rm -rf "$G"; mkdir -p "$G"
node "$T/two-documents.mjs" "$G/run" "$N/gateway-final-trace-2" "$N/sets/2/catalog" "$N/local-models-digest/note/location.local-test.json" > "$G/answer.txt" 2>&1 &
client=$!
for id in one two; do
  while [ ! -f "$G/run/begin-$id" ] && kill -0 $client 2>/dev/null; do sleep 0.1; done
  P="$(ps -axo pid=,command= | grep ' stdio ' | grep 'measure/two/run/space' | grep -v grep | awk '{print $1}' | head -1)"
  [ -n "$P" ] && sample "$P" 5 -file "$G/$id.txt" > /dev/null 2>&1
done
wait $client; cat "$G/answer.txt"
