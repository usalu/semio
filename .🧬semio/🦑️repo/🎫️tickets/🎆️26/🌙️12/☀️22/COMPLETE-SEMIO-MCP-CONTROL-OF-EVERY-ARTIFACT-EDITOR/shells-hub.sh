#!/bin/sh
# 🌎️ Hub crates in the frozen copy: sh shells-hub.sh <log name> check|test <cargo arguments>; result in 🗑️generated/shells/<log name>.{log,exit}
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; L="$T/🗑️generated/shells"; mkdir -p "$L"; n="$1"; verb="$2"; shift 2; rm -f "$L/$n.exit"
NATIVE_FIRST=1 NATIVE_MEMORY="${NATIVE_MEMORY:-2600}" sh "$T/native-cargo.sh" "$verb" --offline "$@" > "$L/$n.log" 2>&1; echo $? > "$L/$n.exit"
echo "exit $(cat "$L/$n.exit")"; python3 "$T/errors.py" "$L/$n.log"; LC_ALL=C grep -aE "^test result|^test .*FAILED|guard ended|panicked at" "$L/$n.log" | cut -c1-220
