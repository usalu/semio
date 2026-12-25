#!/bin/bash
# 🌱️ Compiles .cache/native-mcp/live-next in one build turn: bash next-round.sh <label> gateway|note|<component package>… ; `gateway` is semio-os-mcp for this machine, every other name a component for wasm32-wasip2, all of those in one Cargo call. Run it detached. Logs: 🗑️generated/live-tree/next/<label>-host.log and -guest.log, end marks in <label>.done.
T="$(cd "$(dirname "$0")" && pwd)"; cd /Users/ueli/Documents/semio || exit 1
O="$T/🗑️generated/live-tree/next"; C="$PWD/.cache/native-mcp"; mkdir -p "$O"
export NATIVE_FIRST=1 NATIVE_NEXT="${NATIVE_NEXT:-1}" NATIVE_SOURCE="$C/live-next" NATIVE_MEMORY="${NATIVE_MEMORY:-3072}"
if [ "$1" != --inside ]; then rm -f "$O/$1.done"; while :; do NATIVE_HOLD_MEMORY=1536 sh "$T/native-cargo.sh" --hold bash "$T/next-round.sh" --inside "$@"; code=$?; [ "$code" -eq 2 ] && [ ! -f "$O/$1.done" ] || exit "$code"; echo "$(date +%T) no memory for this round, the turn is given back, again in 90 s" >&2; sleep 90; done; fi
shift; label="$1"; shift; host=""; guest=()
! head -1 "$T/report-live-tree.md" | grep -q "in use: .*gateway agent\|in use: staged files" || exit 2
python3 "$T/next-state.py" "in use: round $label compiles from it"; trap 'python3 "$T/next-state.py" "free: no round of the live-tree session compiles" "round $label "' EXIT
for p in "$@"; do if [ "$p" = gateway ]; then host=1; else guest+=(-p "$p"); fi; done
common=(--target-dir "$C/t/night" --config "build.build-dir=\"$C/b/night\"")
if [ -n "$host" ]; then sh "$T/native-cargo.sh" check --offline --keep-going -p semio-os-mcp "${common[@]}" > "$O/$label-host.log" 2>&1; echo "host $? $(date +%T)" >> "$O/$label.done"; fi
if [ ${#guest[@]} -gt 0 ]; then sh "$T/native-cargo.sh" check --offline --keep-going --manifest-path 🌎️hub/Cargo.toml --target wasm32-wasip2 --lib "${guest[@]}" "${common[@]}" > "$O/$label-guest.log" 2>&1; echo "guest $? $(date +%T)" >> "$O/$label.done"; fi
