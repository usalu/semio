#!/bin/sh
# 🔴️ Runs the live harness over each plugin sample-wave.sh has finished, one after another, with the gateway-live present at that moment: sh sample-live.sh
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; E="$T/🗑️generated/editors"; done_list="$E/sample-ran.txt"; : >> "$done_list"; : >> "$E/sample-built.txt"
while [ "$(wc -l < "$done_list")" -lt 7 ]; do
  plugin="$(sed -n "$(($(wc -l < "$done_list") + 1))p" "$E/sample-built.txt")"
  [ -n "$plugin" ] || { sleep 60; continue; }
  if [ "$(tail -1 "$E/model-$plugin-sample.log")" = "exit 0" ]; then
    node "$T/all-editors.mjs" --gateway .cache/native-mcp/gateway-live --catalog '.cache/native-mcp/src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated' --models .cache/native-mcp/local-models/location.local-test.json --timeout 300 "$plugin" > "$E/live-$plugin-sample.log" 2>&1
  fi
  echo "$plugin" >> "$done_list"
done
