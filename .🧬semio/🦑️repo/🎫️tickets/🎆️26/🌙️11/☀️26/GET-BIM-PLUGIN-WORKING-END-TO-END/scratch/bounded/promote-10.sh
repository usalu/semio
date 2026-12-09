#!/bin/sh
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END"
F="🧰️framework"
B="$F/🛍️products/🦑️repo/🔨️modules/📚️library"
A="$B/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers"
R="$B/🏗️build/🏡️resident/🧪️tests"
W="$F/🔨️modules/🏃️process/🏗️build/🌡️host-capacity"
LAND=$(find "$B/🏗️build/🚉️land" -path "*🧪️tests*" -name "🟦️.ts" | sort)
set -- "$B/🏗️build/🏛️sealed/✅️verification/🧪️tests/🟦️.ts" "$A/🔒️read-session/🧪️tests/🟦️.ts" "$A/🧪️tests/🧊️memo/🟦️.ts" \
 "$R/📈️grant-growth/🟦️.ts" "$R/🪫️reservation-shrink/🟦️.ts" \
 "$B/🏗️build/🕸️graph/📥️load/💾️owner-checkpoint/🧪️tests/🟦️.ts" "$B/🏗️build/🧠️memory/📋️slice-report/🧪️tests/🟦️.ts" \
 "$W/🛡️warden/⏯️resume/🧪️tests/🟦️.ts" "$W/🛡️warden/🧪️tests/🟦️.ts" \
 "$W/🧪️tests/📣️need/🟦️.ts" "$W/🧪️tests/🚪️gate/🟦️.ts" "$W/🧪️tests/💤️idle-grant/🟦️.ts" "$W/🧪️tests/🚏️idle-reservation/🟦️.ts" \
 "$R/🔄️reload/🟦️.ts" "$R/🏛️service/🟦️.ts" "$R/⏲️service-exit/🟦️.ts" "$R/🪦️service-end/🟦️.ts" "$R/🫥️quiet-service/🟦️.ts"
S="$B/🏗️build/🏛️sealed/🧪️tests"
set -- "$@" "$S/🗂️store/🟦️.ts" "$S/🔀️interleavings/🟦️.ts"
set -- "$@" "$F/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🛤️native/🧪️tests/🟦️.ts"
for f in $LAND; do set -- "$@" "$f"; done
for f in "$@"; do [ -f "$f" ] || echo "MISSING $f"; done
SEMIO_REPO_SEAL=promote SEMIO_MACHINE_STATE_DIRECTORY=$PWD/.cache repo test-file --lang=en "$@" > "$T/🗑️generated/promote-10h.log" 2>&1
echo "EXIT $?" >> "$T/🗑️generated/promote-10h.log"
