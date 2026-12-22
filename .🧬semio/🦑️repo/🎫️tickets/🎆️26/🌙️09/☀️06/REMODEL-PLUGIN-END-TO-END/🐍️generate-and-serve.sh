#!/bin/sh
# 🎮️ Regenerates the plugin catalog, checks remodel's dev host and serves the built remodel playground. Usage (repo root): sh <this file>
bun=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
out="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated"
export PATH="$(dirname "$bun"):$PATH" SEMIO_WORKSPACE_ROOT="$PWD" BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_LANGUAGE=en
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioBuild/state SEMIO_DEV_STALE_COMPONENT_POLICY=serve
"$bun" ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts repo run @semio-tech/s-dev-composition:generate --exclude-dependencies > "$out/catalog-generate.log" 2>&1
echo "generate exit $?"
grep 'variant: "remodel"' "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🎮️playgrounds/🟦️.ts" | grep -q devContribution || { echo "catalog lacks the remodel host"; exit 1; }
"$bun" test "./✏️s/🔌️plugins/📸️remodel/🧪️tests/🧭️dev-route/🟦️.ts" 2>&1 | tail -4
exec "$bun" ./📜️script.ts dev playground remodel react prototype --serve-existing > "$out/react-serve.log" 2>&1
