#!/bin/zsh
# 🧭 Run browser scopes in two guarded retained reservations.
set -u
T=${0:A:h}
G="$T/🗑️generated"
B=${BUN_BINARY:-$(SEMIO_LANGUAGE=en repo tools exec --light bun -- -p process.execPath)} || exit $?
cd "$T" || exit 1
mkdir -p "$G" || exit 1

check_publications() {
  local process robotic
  process=$("$B" "$T/publish-hub.ts" process --verify --with-provenance 2>> "$G/$V-publications.txt") &&
    robotic=$("$B" "$T/publish-hub.ts" process-extension-robotic --verify --with-provenance 2>> "$G/$V-publications.txt") &&
    [[ "$process" == "$EXPECTED_PROCESS_IDENTITY" && "$robotic" == "$EXPECTED_ROBOTIC_IDENTITY" ]] &&
    "$B" "$T/activate-published-process.ts" --verify >> "$G/$V-publications.txt" 2>&1
}

if [[ ${1:-} == --inner ]]; then
  stage=${2:-}
  case "$stage" in light) minimum=1800 ;; heavy) minimum=2600 ;; *) exit 2 ;; esac
  python3 -c 'import json,os,sys; p=json.loads(os.environ.get("SEMIO_HOST_CAPACITY_PLAN", "null")); g=os.environ.get("SEMIO_HOST_CAPACITY_GRANT"); sys.exit(0 if isinstance(p,dict) and g and p.get("id")==g and p.get("memoryMegabytes",0)>=int(sys.argv[1]) and os.environ.get("SEMIO_HOST_CAPACITY")!="off" else 1)' "$minimum" || exit 1
  fail=0
  check_publications || exit 1
  if [[ "$stage" == light ]]; then
    python3 "$T/browser-serial-batch.py" "$V" light || fail=1
    check_publications || exit 1
    exit $fail
  fi
  if [[ -f "$G/$V-viewer-report.json" ]] && grep -Fq 'plugin.internal.prior-outcome' "$G/$V-viewer-report.json"; then
    TAG="$V-viewer-close-diagnostic" SCENARIO=process-actions-viewer-close-diagnostic.json PRELOAD_FILE=actions-preload.js LIGHT=1 BIDI_PORT=9547 BROWSER_MEMORY="$minimum" SEMIO_SCHEDULER_DIRECTORY="$G/$V-viewer-close-diagnostic-scheduler" ./run-forest-render.sh > "$G/$V-viewer-close-diagnostic-supervisor.txt" 2>&1 || true
    check_publications || exit 1
  fi
  python3 "$T/browser-serial-batch.py" "$V" heavy || fail=1
  check_publications || exit 1
  setopt NULL_GLOB
  for round in 1 2 3; do
    base="$V-chain-$round"
    existing=("$G/$base".* "$G/$base"-*)
    (( ${#existing} == 0 )) || { print -ru2 -- "Chain tag already has outputs: $base"; exit 1; }
    (setopt NO_CLOBBER; print -r -- $$ > "$G/$base.claim") 2>/dev/null || exit 1
    SEMIO_SCHEDULER_DIRECTORY="$G/$V-chain-$round-scheduler" V="$V-chain-$round" WU_BUN="$B" BROWSER_MEMORY=2600 BIDI_PORT=9579 ./run-wu-chain.sh > "$G/$V-chain-$round.log" 2>&1 || fail=1
    check_publications || exit 1
  done
  history_reference_args=()
  [[ ${PROCESS_BROWSER_HISTORY_REFERENCE:-0} == 1 ]] && history_reference_args=(--require-history-reference)
  [[ -n ${PROCESS_BROWSER_HISTORY_CAPABILITY_SCENARIO:-} ]] && history_reference_args+=(--require-history-capability "$PROCESS_BROWSER_HISTORY_CAPABILITY_SCENARIO")
  python3 "$T/composite-browser-oracle.py" "$V" "${history_reference_args[@]}" --process "${EXPECTED_PROCESS_IDENTITY/ /:}" --robotic "${EXPECTED_ROBOTIC_IDENTITY/ /:}" --world-chain "1=$V-chain-1" --world-chain "2=$V-chain-2" --world-chain "3=$V-chain-3" --fixture-receipt "$BROWSER_FIXTURE_DIRECTORY/receipt.json" > "$G/$V-composite.json" || fail=1
  check_publications || exit 1
  exit $fail
fi

preflight_only=0
history_capability=0
for flag in "$@"; do
  case "$flag" in
    --preflight-only) preflight_only=1 ;;
    --history-reference) export PROCESS_BROWSER_HISTORY_REFERENCE=1 ;;
    --history-capability) history_capability=1 ;;
    *) print -ru2 'Expected --preflight-only, --history-reference, or --history-capability'; exit 2 ;;
  esac
done
V=${V:-grouped-$(date +%Y%m%d%H%M%S)-$$}
[[ "$V" =~ '^[A-Za-z0-9][A-Za-z0-9._-]{0,40}$' ]] || { print -ru2 'Invalid V'; exit 2; }
if (( ! preflight_only )); then
  [[ ${EXPECTED_PROCESS_IDENTITY:-} =~ '^[0-9a-f]{64} [0-9a-f]{64}$' && ${EXPECTED_ROBOTIC_IDENTITY:-} =~ '^[0-9a-f]{64} [0-9a-f]{64}$' ]] || { print -ru2 'Expected Process and Robotic identities required'; exit 2; }
  export EXPECTED_PROCESS_IDENTITY EXPECTED_ROBOTIC_IDENTITY
fi
export V BUN_BINARY="$B" SEMIO_LANGUAGE=en
setopt NULL_GLOB
existing=("$G/$V".* "$G/$V"-*)
(( ${#existing} == 0 )) || { print -ru2 'V already has outputs'; exit 2; }
(setopt NO_CLOBBER; print -r -- $$ > "$G/$V-group.claim") 2>/dev/null || exit 2
preview=
runner=
terminal_file=
phase=preview
source "$T/wait-for-terminal.zsh"
finish() {
  local rc=$?
  if [[ -n "$runner" ]]; then
    kill -CONT "$runner" 2>/dev/null
    kill -TERM "$runner" 2>/dev/null
    wait_for_terminal "$runner" "$terminal_file" || true
  fi
  if [[ -n "$preview" ]]; then kill -TERM "$preview" 2>/dev/null; wait "$preview" 2>/dev/null; fi
  printf '%s status=%s\n' "$phase" "$rc" > "$G/$V-group.status"
}
trap finish EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
phase=preflight
if (( history_capability )); then
  mkdir "$G/$V-scenario-inputs" || exit 1
  export PROCESS_BROWSER_HISTORY_CAPABILITY_SCENARIO="🗑️generated/$V-scenario-inputs/history-capability.json"
  repo tools exec --light node -- "$T/prepare-history-capability-case.mjs" "$T/$PROCESS_BROWSER_HISTORY_CAPABILITY_SCENARIO" || exit 1
fi
scenario_files=$(python3 "$T/browser-serial-batch.py" --scenario-files) || exit 1
scenario_inputs=("${(@f)scenario_files}" process-actions-wu.json process-actions-viewer-close-diagnostic.json)
export BROWSER_FIXTURE_DIRECTORY="$G/$V-fixtures"
fixture_source="$G/$V-fixture-inputs"
repo tools exec --light python3 -- "$T/validate-process-inventory.py" > "$G/$V-preflight.log" 2>&1 || exit 1
repo tools exec --light node -- "$T/test-process-machine-matrix.mjs" >> "$G/$V-preflight.log" 2>&1 || exit 1
repo tools exec --light python3 -- "$T/prepare-process-browser-fixtures.py" "$fixture_source" >> "$G/$V-preflight.log" 2>&1 || exit 1
repo tools exec --light node -- "$T/validate-process-scenarios.mjs" "--stage=$BROWSER_FIXTURE_DIRECTORY" "--fixture-source=$fixture_source" "${scenario_inputs[@]}" >> "$G/$V-preflight.log" 2>&1 || exit 1
if (( preflight_only )); then
  phase=preflight-complete
  exit 0
fi
phase=preview
provided_preview=${BROWSER_PREVIEW_PID:-}
if [[ -n "$provided_preview" ]]; then
  if [[ ! "$provided_preview" =~ '^[1-9][0-9]*$' || $(ps -p "$provided_preview" -ww -o args=) != *serve-6022.sh* ]]; then
    print -ru2 'Provided Process preview supervisor is absent'
    exit 1
  fi
  deadline=$((SECONDS + 120))
  until curl -sf --max-time 5 -o /dev/null http://127.0.0.1:6022/; do
    kill -0 "$provided_preview" 2>/dev/null && (( SECONDS < deadline )) || exit 1
    sleep 3
  done
elif ! curl -sf --max-time 5 -o /dev/null http://127.0.0.1:6022/; then
  SEMIO_SCHEDULER_DIRECTORY="$G/$V-preview-scheduler" ./serve-6022.sh > "$G/$V-preview.log" 2>&1 &
  preview=$!
  printf '%s\n' "$preview" > "$G/$V-preview.pid"
  while true; do
    kill -0 "$preview" 2>/dev/null || exit 1
    curl -sf --max-time 5 -o /dev/null http://127.0.0.1:6022/ && break
    sleep 3
  done
fi
check_publications || exit 1
phase=hub
V="$V-hub" ACC_ONLY=hub ./acceptance.sh > "$G/$V-hub.log" 2>&1 || exit 1
check_publications || exit 1
run_grant() {
  local stage=$1 memory=$2 result
  terminal_file="$G/$V-$stage-guarded.status"
  SEMIO_ADMISSION_STATUS_FILE="$terminal_file" SEMIO_SCHEDULER_DIRECTORY="$G/$V-$stage-outer-scheduler" python3 "$T/guard-admitted-command.py" repo capacity run --memory="$memory" --cpu=1 -- zsh "$T/run-grouped-browser-acceptance.sh" --inner "$stage" > "$G/$V-$stage-grant.log" 2>&1 &
  runner=$!
  wait_for_terminal "$runner" "$terminal_file"; result=$?
  runner=
  return "$result"
}
phase=light
light_result=0
run_grant light 1800 || light_result=$?
check_publications || exit 1
phase=heavy
heavy_result=0
run_grant heavy 2600 || heavy_result=$?
check_publications || exit 1
[[ "$light_result" == 0 && "$heavy_result" == 0 ]] || exit 1
phase=complete
