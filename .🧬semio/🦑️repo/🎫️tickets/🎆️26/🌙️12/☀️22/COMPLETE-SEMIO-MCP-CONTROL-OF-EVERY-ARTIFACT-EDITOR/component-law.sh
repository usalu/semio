#!/bin/sh
# 🧪️ Runs the history-verb law on a real note component in the optimised `live` profile, as the gateway runs live: the
# unoptimised guest exceeds every wall budget and holds the queue for tens of minutes. Queue it with --hold.
# NATIVE_FIRST=1 NATIVE_NEXT=3 NATIVE_MEMORY=2600 sh "$T/native-cargo.sh" --hold sh "$T/component-law.sh" <location file>
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
export NATIVE_FIRST=1 NATIVE_MEMORY=2600
models="${1:-$PWD/.cache/native-mcp/local-models/note/location.local-test.json}"
set -- $(python3 -c 'import json;print("\n".join("--config=profile.live.package.%s.opt-level=%s"%(row["package"],row["optLevel"]) for row in json.load(open("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/📋️constraints/🔣️.json"))["groups"]["repository"]["native"]))')
SEMIO_MCP_COMPONENT_MODELS="$(cat "$models")" exec sh "$T/native-cargo.sh" test "$@" --offline -p semio-os-mcp --lib --profile live --config 'profile.live.inherits="dev"' --config 'profile.live.opt-level=1' --config 'profile.live.debug=false' --config 'profile.live.debug-assertions=false' --config 'profile.live.overflow-checks=false' -- --ignored history_verbs_run_as_guest_jobs
