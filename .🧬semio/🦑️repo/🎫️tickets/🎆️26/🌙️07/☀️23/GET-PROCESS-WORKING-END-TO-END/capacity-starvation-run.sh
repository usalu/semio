#!/bin/sh
cd "$(dirname "$0")/../../../../../../.." || exit 1
H="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity"
find "$H/🧪️tests" -mindepth 2 -name '🟦️.ts' | grep -v "🚪️gate/🟦️.ts" | tr '\n' '\0' | xargs -0 repo test-file
