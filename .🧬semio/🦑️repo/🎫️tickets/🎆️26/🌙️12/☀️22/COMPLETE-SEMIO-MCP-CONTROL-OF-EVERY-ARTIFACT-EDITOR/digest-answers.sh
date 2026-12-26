#!/bin/sh
# 🔁️ The answers check on the 7-edit note: history, undo, redo, a new edit, reopen with the digest note, then the state, revision and history of the old note on the same stored note: sh digest-answers.sh
T="$(cd "$(dirname "$0")" && pwd)"; ROOT=/Users/ueli/Documents/semio; G="$T/🗑️generated"; O="$G/digest/answers"; mkdir -p "$O"
export SOAK_CATALOG="$ROOT/.cache/native-mcp/final-src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"; gateway="$ROOT/.cache/native-mcp/gateway-final-trace-2"
for models in digest trace2; do
  export SOAK_MODELS="$ROOT/.cache/native-mcp/local-models-$models/note/location.local-test.json"
  echo "== $models $(date +%T) load $(sysctl -n vm.loadavg)"
  mode=""; [ "$models" = digest ] || mode=read
  DIGEST_OPS="$mode" node "$T/digest-ops.mjs" "$G/store-cuts/cut7" "$O/$models" "$gateway"
done
python3 - "$O" <<'PY'
import json,sys
a,b=[json.load(open(f"{sys.argv[1]}/{n}/as-opened.json")) for n in ('digest','trace2')]
for key in a:
    print(f"old against new, {key}: {'the same' if a[key]==b[key] else 'DIFFERENT '+json.dumps(a[key])[:300]+' | '+json.dumps(b[key])[:300]}")
PY
