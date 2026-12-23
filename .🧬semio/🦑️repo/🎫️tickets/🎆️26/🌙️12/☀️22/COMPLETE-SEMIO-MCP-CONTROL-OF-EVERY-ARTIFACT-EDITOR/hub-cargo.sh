#!/bin/sh
cd /Users/ueli/Documents/semio || exit 1
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR"
L="$T/🗑️generated/A/$1.log"
rm -f "$L.done"
shift
sh "$T/native-cargo.sh" "$@" --offline --keep-going --jobs 5 --manifest-path "🌎️hub/Cargo.toml" > "$L" 2>&1
echo $? > "$L.done"
