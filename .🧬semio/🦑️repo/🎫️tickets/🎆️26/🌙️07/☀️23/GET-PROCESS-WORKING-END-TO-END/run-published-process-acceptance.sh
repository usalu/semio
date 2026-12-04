#!/bin/zsh
# 🧪️ Runs published Process browser acceptance against an explicitly identified activation.
T=${0:A:h}
G="$T/🗑️generated"
B=${BUN_BINARY:-bun}
V=${V:-process-published-$(date +%Y%m%d%H%M%S)-$$}
export SEMIO_LANGUAGE=en SEMIO_SCHEDULER_DIRECTORY="${SEMIO_SCHEDULER_DIRECTORY:-$G/browser-publish-scheduler}"
cd "$T" || exit 1
[[ "$V" =~ '^[A-Za-z0-9._-]+$' ]] || { print -ru2 -- "Invalid run tag"; exit 1; }
[[ "$EXPECTED_PROCESS_IDENTITY" =~ '^[0-9a-f]{64} [0-9a-f]{64}$' && "$EXPECTED_ROBOTIC_IDENTITY" =~ '^[0-9a-f]{64} [0-9a-f]{64}$' ]] || {
  print -ru2 -- "Set EXPECTED_PROCESS_IDENTITY and EXPECTED_ROBOTIC_IDENTITY to the expected wasm and provenance SHA-256 pair"
  exit 1
}
mkdir -p "$G" || exit 1
setopt NULL_GLOB
tags=("$V" "$V-published" "$V-world-focus" "$V-historyedit-focus")
for n in panels docs place steps transfer history viewer responsive locale tutorial-recording historyedit world machines-all machines-update machines-import machines-closed-glb machines-metal machines-concrete machines-robotic reconnect edited-roundtrip viewer-copy interactions cancel-load load-trace role-cycle; do
  tags+=("$V-$n")
done
for round in a b c; do
  tags+=("$V-world-$round" "$V-world-$round-world")
  for n in 1 2 3; do tags+=("$V-world-$round-$n-wu"); done
done
typeset -U tags
for tag in "${tags[@]}"; do
  matches=("$G/$tag".* "$G/$tag"-* "$G/acc-$tag"-*)
  if (( ${#matches} )); then
    print -ru2 -- "Process browser acceptance requires fresh run tags: $tag"
    exit 1
  fi
done
for tag in "${tags[@]}"; do
  if ! (setopt NO_CLOBBER; print -r -- $$ > "$G/$tag.claim") 2>/dev/null; then
    print -ru2 -- "Process browser acceptance could not claim run tag: $tag"
    exit 1
  fi
done
phase=preview
trap 'rc=$?; printf "%s status=%s\n" "$phase" "$rc" > "$G/$V.status"' EXIT
check_publications() {
  local process robotic
  process=$("$B" "$T/publish-hub.ts" process --verify --with-provenance 2>> "$G/$V-receipts.txt") &&
    robotic=$("$B" "$T/publish-hub.ts" process-extension-robotic --verify --with-provenance 2>> "$G/$V-receipts.txt") &&
    [[ "$process" == "$EXPECTED_PROCESS_IDENTITY" && "$robotic" == "$EXPECTED_ROBOTIC_IDENTITY" ]] &&
    "$B" "$T/activate-published-process.ts" --verify >> "$G/$V-receipts.txt" 2>&1
}
check_report() {
  python3 - "$1" "$EXPECTED_PROCESS_IDENTITY" "$EXPECTED_ROBOTIC_IDENTITY" <<'PYTHON'
import json, sys
try:
    run = json.load(open(sys.argv[1], encoding="utf-8"))["run"]
    if run["passed"] is not True or run["ranSteps"] != run["expectedSteps"]:
        raise ValueError("scenario did not pass all steps")
    for key, expected in (("hubReceipt", sys.argv[2]), ("roboticReceipt", sys.argv[3])):
        receipt = run[key]
        if f"{receipt['wasmSha256']} {receipt['provenanceSha256']}" != expected:
            raise ValueError(f"{key} does not match the expected publication")
except (OSError, ValueError, KeyError, TypeError) as error:
    print(f"invalid report or publication identity: {error}", file=sys.stderr)
    sys.exit(1)
PYTHON
}
phase=prior-focus
if [[ -n "$PRIOR_HISTORYEDIT_FOCUS_TAG" ]]; then
  prior_historyedit_hash=$(python3 "$T/validate-prior-focus.py" "$PRIOR_HISTORYEDIT_FOCUS_TAG" historyedit "$EXPECTED_PROCESS_IDENTITY" "$EXPECTED_ROBOTIC_IDENTITY") || exit 1
fi
if [[ -n "$PRIOR_WORLD_FOCUS_TAG" ]]; then
  prior_world_hash=$(python3 "$T/validate-prior-focus.py" "$PRIOR_WORLD_FOCUS_TAG" world "$EXPECTED_PROCESS_IDENTITY" "$EXPECTED_ROBOTIC_IDENTITY") || exit 1
fi
phase=preview
if ! curl -sf --max-time 5 -o /dev/null http://127.0.0.1:6022/; then
  nohup ./serve-6022.sh > "$G/$V-preview.txt" 2>&1 < /dev/null &
  preview=$!
  printf '%s\n' "$preview" > "$G/$V-preview.pid"
  until curl -sf --max-time 5 -o /dev/null http://127.0.0.1:6022/; do
    kill -0 "$preview" 2>/dev/null || exit 1
    sleep 4
  done
fi
check_publications || exit 1
V="$V-published" ACC_ONLY=hub ./acceptance.sh > "$G/$V-verify.txt" 2>&1 || exit $?
check_publications || exit 1
phase=focused
python3 - "$G/$V-world-focus.json" <<'PYTHON'
from pathlib import Path
import json
import sys

rows = json.loads(Path("process-actions-world.json").read_text())
focused = rows[:3] + [row for row in rows[3:] if row["name"].startswith(("X0 ", "F", "H", "K", "D"))]
Path(sys.argv[1]).write_text(json.dumps(focused, ensure_ascii=False, indent=2) + "\n")
PYTHON
[[ $? == 0 ]] || exit 1
if [[ -z "$PRIOR_WORLD_FOCUS_TAG" ]]; then
  (
    LIGHT=1 BROWSER_MEMORY=1800 BIDI_PORT=9578 TAG="$V-world-focus" PRELOAD_FILE=actions-preload.js SCENARIO="🗑️generated/$V-world-focus.json" ./run-forest-render.sh > "$G/$V-world-focus.supervisor" 2>&1
    printf '%s\n' "$?" > "$G/$V-world-focus.done"
  ) &
  world_focus_pid=$!
  if [[ ${BROWSER_SERIAL:-0} == 1 ]]; then
    until [[ -s "$G/$V-world-focus.done" ]]; do
      kill -0 "$world_focus_pid" 2>/dev/null || exit 1
      sleep 8
    done
  fi
fi
if [[ -z "$PRIOR_HISTORYEDIT_FOCUS_TAG" ]]; then
  (
    LIGHT=1 BROWSER_MEMORY=2600 BIDI_PORT=9538 TAG="$V-historyedit-focus" PRELOAD_FILE=actions-preload.js SCENARIO=process-actions-historyedit.json ./run-forest-render.sh > "$G/$V-historyedit-focus.supervisor" 2>&1
    printf '%s\n' "$?" > "$G/$V-historyedit-focus.done"
  ) &
  historyedit_pid=$!
fi
until [[ ( -n "$PRIOR_WORLD_FOCUS_TAG" || -s "$G/$V-world-focus.done" ) && ( -n "$PRIOR_HISTORYEDIT_FOCUS_TAG" || -s "$G/$V-historyedit-focus.done" ) ]]; do
  [[ -n "$PRIOR_WORLD_FOCUS_TAG" || -s "$G/$V-world-focus.done" ]] || kill -0 "$world_focus_pid" 2>/dev/null || exit 1
  [[ -n "$PRIOR_HISTORYEDIT_FOCUS_TAG" || -s "$G/$V-historyedit-focus.done" ]] || kill -0 "$historyedit_pid" 2>/dev/null || exit 1
  sleep 8
done
if [[ -z "$PRIOR_WORLD_FOCUS_TAG" ]]; then
  [[ $(cat "$G/$V-world-focus.done") == 0 ]] && check_report "$G/$V-world-focus-report.json" || exit 1
else
  [[ $(python3 "$T/validate-prior-focus.py" "$PRIOR_WORLD_FOCUS_TAG" world "$EXPECTED_PROCESS_IDENTITY" "$EXPECTED_ROBOTIC_IDENTITY") == "$prior_world_hash" ]] || exit 1
fi
if [[ -z "$PRIOR_HISTORYEDIT_FOCUS_TAG" ]]; then
  [[ $(cat "$G/$V-historyedit-focus.done") == 0 ]] && check_report "$G/$V-historyedit-focus-report.json" || exit 1
else
  [[ $(python3 "$T/validate-prior-focus.py" "$PRIOR_HISTORYEDIT_FOCUS_TAG" historyedit "$EXPECTED_PROCESS_IDENTITY" "$EXPECTED_ROBOTIC_IDENTITY") == "$prior_historyedit_hash" ]] || exit 1
fi
check_publications || exit 1
phase=browser
(
  V="$V" ACC_ONLY=browser ./acceptance.sh > "$G/$V-browser.txt" 2>&1
  printf '%s\n' "$?" > "$G/$V-browser.status"
) &
browser_pid=$!
if [[ ${BROWSER_SERIAL:-0} == 1 ]]; then
  until [[ -s "$G/$V-browser.status" ]]; do
    kill -0 "$browser_pid" 2>/dev/null || exit 1
    sleep 8
  done
fi
fail=0
for round in a b c; do
  check_publications || exit 1
  V="$V-world-$round" WU_BUN="$B" BIDI_PORT=9579 ./run-wu-chain.sh > "$G/$V-world-$round.txt" 2>&1
  rc=$?
  printf '%s exit=%s\n' "$round" "$rc" >> "$G/$V-world-chains.status"
  [[ "$rc" == 0 ]] && check_publications || fail=1
done
printf 'done fail=%s\n' "$fail" >> "$G/$V-world-chains.status"
until [[ -s "$G/$V-browser.status" ]]; do
  kill -0 "$browser_pid" 2>/dev/null || exit 1
  sleep 8
done
[[ "$fail" == 0 && $(cat "$G/$V-browser.status") == 0 ]] || exit 1
check_publications || exit 1
phase=browser-complete
