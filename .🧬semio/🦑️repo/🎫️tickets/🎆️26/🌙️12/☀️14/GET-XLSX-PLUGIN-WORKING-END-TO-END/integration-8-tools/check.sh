#!/bin/sh
# 🔎️ Every static check of Z/integration-8. Usage: sh check.sh
D="$(cd "$(dirname "$0")" && pwd)"
T="$D/.."
R="$(cd "$T/../../../../../../.." && pwd)"
Z=/private/tmp/claude-501/s/738254330466/scratchpad
cd "$R" || exit 2
export SPLIT_I="$Z/integration-8-work/input" SPLIT_OUT="$Z/integration-8"
"$R/.venv/bin/python" "$T/split-base-tools/verify.py"
"$R/.venv/bin/python" "$T/split-base-tools/dups.py"
"$R/.venv/bin/python" -I "$T/compile-rules-check.py" "$Z/integration-8" | grep -v '^note'
repo tools exec --light bun -- "$T/split-base-tools/limits.ts" "$Z/integration-8" 2>&1 | grep '^xlsx'
[ ! -f "$D/hunt.py" ] || "$R/.venv/bin/python" -I "$D/hunt.py" "$Z/integration-8"
