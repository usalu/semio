#!/bin/zsh
# 🧪️ WM1 proof, one slot: merge module tests, land drift + land tests, then tsc over the touched files, all on the overlay. usage: prove.sh <overlay>
O=$1; M="🧰️framework/🛍️products/🦑️repo/🔨️modules"; L="$M/📚️library/🏗️build/🚉️land"; MG="$M/🤝️shared-worktree/🔁️replica/🔀️merge"
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_TEST_PYTHON_BINARY=/Users/ueli/Documents/semio/.cache/b/t/m/python/interpreters/cpython-3.14.4-macos-aarch64-none/bin/python3.14
cd "$O/$MG" && echo "== merge tests" && bun test --timeout 120000 ./🧪️tests/🟦️.ts 2>&1 | tail -25
cd "$O/$L" && echo "== land drift tests" && bun test --timeout 120000 ./🧪️tests/🌊️drift/🟦️.ts 2>&1 | tail -25
cd "$O/$L/🎭️stage-run/⛓️chain/🧮️apply" && echo "== stage chain apply tests" && bun test --timeout 120000 ./🧪️tests/🟦️.ts 2>&1 | tail -25
cd "$O/$L" && echo "== land tests (rebase, new-file bases, settle)" && bun test --timeout 120000 ./🧪️tests/🟦️.ts -t "rebase|merge|new file|stale|base" 2>&1 | tail -25
