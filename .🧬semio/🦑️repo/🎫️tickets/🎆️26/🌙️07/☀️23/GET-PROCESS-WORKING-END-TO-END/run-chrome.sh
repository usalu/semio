#!/bin/zsh
# 🌐️ Runs the named process-actions-*.json scenarios serially in installed Chrome against the served app, each under its own capacity grant; usage: [SCENARIO_DIR=<dir>] V=<tag> ./run-chrome.sh name... (scenarios and results live in SCENARIO_DIR, default this folder)
T=${0:A:h}
S=${SCENARIO_DIR:-$T}
G="$S/🗑️generated"
B=${BUN_BINARY:-$(SEMIO_LANGUAGE=en repo tools exec --light bun -- -p process.execPath)} || exit $?
V=${V:-c}
cd "$T" || exit 1
for n in "$@"; do
  SCENARIO_DIR="$S" PROCESS_ACTION_PRELOAD=1 SCENARIO=$([ -f "$S/process-actions-$n.json" ] && echo process-actions-$n.json || echo process-$n.json) TAG=$V-$n repo capacity run --memory=${BROWSER_MEMORY:-1800} --cpu=1 -- "$B" "$T/verify-process-chrome.ts" "$n" > "$G/$V-$n-out.txt" 2>&1
  s=$?
  echo "$n status=$s $(python3 - "$G/$V-$n-report.json" <<'PY'
import json,sys
try:
    r=json.load(open(sys.argv[1]));print(f"steps={len(r['steps'])} failure={str(r.get('failure'))[:300]}")
except Exception as e: print("noreport",e)
PY
)" | tee -a "$G/$V-summary.txt"
done
