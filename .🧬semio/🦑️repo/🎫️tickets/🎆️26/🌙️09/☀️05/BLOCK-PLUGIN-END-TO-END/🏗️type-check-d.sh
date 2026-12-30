#!/usr/bin/env bash
# 🧾️ Hashes the Block site's import graph of the frozen copy, then type-checks it.
T=$(cd "$(dirname "$0")" && pwd); cd /private/tmp/claude-501/s/068211072079/scratchpad/f; export SEMIO_WORKSPACE_ROOT=$PWD
B=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
SEMIO_IMPORT_HASHES="/private/tmp/claude-501/s/068211072079/scratchpad/evidence-d/import-graph-before-typecheck.sha256" $B "$T/🔎️source-imports.ts" "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🚀️entry/🟦️.ts" "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🏗️builder/🌐️vite/"*.ts
$B node_modules/typescript/bin/tsc -p tsconfig.release-host-types.json --pretty false > "/private/tmp/claude-501/s/068211072079/scratchpad/evidence-d/tsc-frozen.log" 2>&1; echo "tsc exit $?"
grep -c 'error TS' "/private/tmp/claude-501/s/068211072079/scratchpad/evidence-d/tsc-frozen.log"; grep 'error TS' "/private/tmp/claude-501/s/068211072079/scratchpad/evidence-d/tsc-frozen.log" | cut -c1-300 | head -60
