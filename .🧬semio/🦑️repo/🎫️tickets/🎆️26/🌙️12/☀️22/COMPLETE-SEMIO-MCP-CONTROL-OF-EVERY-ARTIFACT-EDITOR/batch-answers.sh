#!/bin/sh
# 🔁️ The answers check of one note model on the 7-edit note (history, undo, redo, new edit, reopen) and its equality with the old note's opened state: sh batch-answers.sh [models name]
T="$(cd "$(dirname "$0")" && pwd)"; ROOT=/Users/ueli/Documents/semio; G="$T/🗑️generated"; models="${1:-batch}"; O="$G/digest/answers"
export SOAK_CATALOG="$ROOT/.cache/native-mcp/final-src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated" SOAK_MODELS="$ROOT/.cache/native-mcp/local-models-$models/note/location.local-test.json"
echo "== $models $(date +%T) load $(sysctl -n vm.loadavg)"
node "$T/digest-ops.mjs" "$G/store-cuts/cut7" "$O/$models" "$ROOT/.cache/native-mcp/gateway-final-trace-2"
python3 - "$O" "$models" <<'PY'
import json,sys
a,b=[json.load(open(f"{sys.argv[1]}/{n}/as-opened.json")) for n in (sys.argv[2],'trace2')]
for key in a:
    print(f"old against {sys.argv[2]}, {key}: {'the same' if a[key]==b[key] else 'DIFFERENT '+json.dumps(a[key])[:300]+' | '+json.dumps(b[key])[:300]}")
r=f"{sys.argv[1]}/{sys.argv[2]}/reopen.json"
try:
    d=json.load(open(r)); rows=lambda s:[(e['editId'],e['applied']) for e in d[s]['entries']]
    print('reopen rows', 'the same' if rows('beforeClose')==rows('afterReopen') else 'DIFFERENT', '| cursor', d['beforeClose']['revision']['cursor'], '->', d['afterReopen']['revision']['cursor'])
except FileNotFoundError: print('no reopen record')
PY
echo "== done $(date +%T)"
