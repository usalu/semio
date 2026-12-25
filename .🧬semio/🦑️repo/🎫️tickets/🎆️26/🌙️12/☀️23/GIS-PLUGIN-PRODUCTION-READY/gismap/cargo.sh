#!/bin/sh
# usage: cargo.sh <log-name> <cargo args...> — one cargo run through the group's locked build script.
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/GIS-PLUGIN-PRODUCTION-READY"
log="$T/gismap/🗑️generated/$1.log"
shift
sh "$T/shared/gis-cargo.sh" "$@" >"$log" 2>&1
echo "exit $?"
grep -E '^(error|warning: unused)|test result|panicked|^ *--> .*(gismap|surface)|has no manifest|^failures:' "$log" | cut -c1-240 | head -60
