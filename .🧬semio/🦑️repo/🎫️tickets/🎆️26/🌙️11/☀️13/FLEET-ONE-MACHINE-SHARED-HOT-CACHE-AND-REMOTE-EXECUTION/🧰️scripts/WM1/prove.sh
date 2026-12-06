#!/bin/zsh
# 🧪️ WM1 proof, one slot: merge module tests, land drift + land tests, then tsc over the touched files, all on the overlay. usage: prove.sh <overlay>
O=$1; M="🧰️framework/🛍️products/🦑️repo/🔨️modules"; L="$M/📚️library/🏗️build/🚉️land"; MG="$M/🤝️shared-worktree/🔁️replica/🔀️merge"
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_TEST_PYTHON_BINARY=/Users/ueli/Documents/semio/.cache/b/t/m/python/interpreters/cpython-3.14.4-macos-aarch64-none/bin/python3.14
cd "$O/$MG" && echo "== merge tests" && bun test --timeout 120000 ./🧪️tests/🟦️.ts 2>&1 | tail -25
cd "$O/$L" && echo "== land drift tests" && bun test --timeout 120000 ./🧪️tests/🌊️drift/🟦️.ts 2>&1 | tail -25
cd "$O/$L/🎭️stage-run/⛓️chain/🧮️apply" && echo "== stage chain apply tests" && bun test --timeout 120000 ./🧪️tests/🟦️.ts 2>&1 | tail -25
cd "$O/$L" && echo "== land tests (rebase, new-file bases, settle)" && bun test --timeout 120000 ./🧪️tests/🟦️.ts -t "rebase|merge|new file|stale|base" 2>&1 | tail -25
echo "== tsc"
R="$O/🧰️framework/🛍️products/🦑️repo"
python3 - "$R" "$M" "$L" "$MG" <<'PY'
import json,sys
r,m,l,g=sys.argv[1:]
files=[l+"/🟦️.ts",l+"/🧭️flow/🟦️.ts",l+"/🧺️batch/🟦️.ts",l+"/🧪️tests/🟦️.ts",l+"/🧪️tests/🌊️drift/🟦️.ts",l+"/🎭️stage-run/⛓️chain/🧮️apply/🟦️.ts",l+"/🎭️stage-run/⛓️chain/🧮️apply/🧪️tests/🟦️.ts",g+"/🟦️.ts",g+"/🧪️tests/🟦️.ts"]
files=["./"+f.split("🦑️repo/")[-1] if "🦑️repo/" in f else "./"+f[len("🧰️framework/🛍️products/🦑️repo/"):] for f in files]
json.dump({"extends":"./tsconfig.json","compilerOptions":{"incremental":False,"noEmit":True,"skipLibCheck":True,"tsBuildInfoFile":None},"include":[],"files":files},open(r+"/tsconfig.wm1.json","w"))
PY
cd "$R" && /Users/ueli/Documents/semio/node_modules/.bin/tsc -p tsconfig.wm1.json --pretty false 2>&1 | tee "$O/tsc.out" | /usr/bin/grep -E '🚉️land|🔀️merge' | head -40; echo "tsc total error lines: $(/usr/bin/grep -c 'error TS' "$O/tsc.out")"
