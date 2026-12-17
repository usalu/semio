#!/bin/zsh
# 🌐️ Runs the named process-actions-*.json scenarios serially in installed Chrome against the served app, each under its own capacity grant; usage: V=<tag> ./run-chrome-scenarios.sh name...  (two-peer[:journey[:locale]] runs the two-client Hub journeys through run-process-two-peer.py; HUB_URL, HUB_SERVE and HUB_CAPABILITY select an already served Hub)
T=${0:A:h}
G="$T/🗑️generated"
B=${BUN_BINARY:-$(SEMIO_LANGUAGE=en repo tools exec --light bun -- -p process.execPath)} || exit $?
V=${V:-c}
cd "$T" || exit 1
for n in "$@"; do
  if [[ $n == two-peer || $n == two-peer:* ]]; then
    parts=("${(@s/:/)n}"); extra=(); [[ -n ${parts[2]:-} ]] && extra+=(--journeys "${parts[2]}"); [[ -n ${parts[3]:-} ]] && extra+=(--locales "${parts[3]}"); [[ -n ${HUB_URL:-} ]] && extra+=(--hub "$HUB_URL" --serve "${HUB_SERVE:?}" --admin-capability "${HUB_CAPABILITY:?}")
    repo capacity run --memory=${BROWSER_MEMORY:-1800} --cpu=1 -- python3 -B "$T/run-process-two-peer.py" --tag "$V-${n//:/-}" "${extra[@]}" > "$G/$V-${n//:/-}-out.txt" 2>&1
    echo "$n status=$? $(python3 -B -c 'import json,sys;print(json.load(open(sys.argv[1])))' "$G/$V-${n//:/-}/status.json" 2>&1 | cut -c1-300)" | tee -a "$G/$V-summary.txt"
    continue
  fi
  PROCESS_ACTION_PRELOAD=1 SCENARIO=process-actions-$n.json TAG=$V-$n repo capacity run --memory=${BROWSER_MEMORY:-1800} --cpu=1 -- "$B" "$T/verify-process-chrome.ts" > "$G/$V-$n-out.txt" 2>&1
  s=$?
  echo "$n status=$s $(python3 - "$G/$V-$n-report.json" <<'PY'
import json,sys
try:
    r=json.load(open(sys.argv[1]));print(f"steps={len(r['steps'])} failure={str(r.get('failure'))[:300]}")
except Exception as e: print("noreport",e)
PY
)" | tee -a "$G/$V-summary.txt"
done
