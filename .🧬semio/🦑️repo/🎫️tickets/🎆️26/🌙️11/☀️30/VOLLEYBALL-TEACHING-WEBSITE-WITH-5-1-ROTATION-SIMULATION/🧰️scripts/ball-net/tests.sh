#!/bin/sh
# 🧪️ Runs staffage test cases through the pinned bun: `sh tests.sh <log-name> <vitest args…>` (for example `sh tests.sh light asset-validation tag-titles` or `sh tests.sh silhouette catalog-silhouette -t volleyball`); the log goes to `<ticket>/🗑️generated/ball-net/tests-<log-name>.txt`.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/VOLLEYBALL-TEACHING-WEBSITE-WITH-5-1-ROTATION-SIMULATION"
name="$1"; shift
mkdir -p "$T/🗑️generated/ball-net"
cd /Users/ueli/Documents/semio && repo tools exec bun -- node_modules/vitest/vitest.mjs run --configLoader native --config "🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🎚️config/🟦️.ts" "$@" > "$T/🗑️generated/ball-net/tests-$name.txt" 2>&1
echo "exit $?" >> "$T/🗑️generated/ball-net/tests-$name.txt"
