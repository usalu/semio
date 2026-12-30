#!/bin/sh
# ▶️ One sweep against the served site: waits until one of two places is free and more than 50 percent memory is free, stops the sweep below 22 percent, and says when the site's start page changed meanwhile.
# usage, from anywhere: sh run-one.sh <evidence name> <script> [step ...]
T=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
cd -- "$T/../../../../../../.." || exit 2
name=$1
script=$2
shift 2
case "$name:$script" in *[!A-Za-z0-9._:-]*|:*|*:) echo "Invalid sweep name or script" >&2; exit 2 ;; esac
export SEMIO_MACHINE_STATE_DIRECTORY="${SEMIO_MACHINE_STATE_DIRECTORY:-$HOME/Library/Caches/semio/state/3f08bbea}" SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}" PDF_JOURNEY_FIXTURES="$T/🗑️generated/fixtures" PDF_ACCEPTANCE_PYTHON="$T/🗑️generated/oracle-venv/bin/python" PDF_PANE_URL="${PDF_PANE_URL:-http://127.0.0.1:6261/}" PDF_STEP_DEADLINE_MS="${PDF_STEP_DEADLINE_MS:-900000}" PDF_SAVE_BOUND_MS="${PDF_SAVE_BOUND_MS:-180000}" PDF_JOURNEY_NOISE="${PDF_JOURNEY_NOISE-DEBUGREFUSE}"
free() {
  free_percent=$(memory_pressure 2>/dev/null | sed -n 's/.*free percentage: \([0-9]*\)%.*/\1/p')
  printf '%s\n' "${free_percent:-100}"
}
# Two sweeps of this ticket may run at once: each holds a numbered folder with its process id, so a crashed run frees its place by itself. Browsers of other sessions count through the free memory only.
slots="$T/🗑️generated/browser-slots"; mkdir -p "$slots"; slot=""
take() {
  for n in ${PDF_BROWSER_SLOTS:-1 2}; do
    owner=$(cat "$slots/$n/pid" 2>/dev/null)
    [ -d "$slots/$n" ] && { [ -z "$owner" ] || ! kill -0 "$owner" 2>/dev/null; } && [ -n "$(find "$slots/$n" -maxdepth 0 -mmin +1 2>/dev/null)" ] && mv "$slots/$n" "$slots/stale-$$-$n" 2>/dev/null
    mkdir "$slots/$n" 2>/dev/null && { echo $$ >"$slots/$n/pid"; slot="$slots/$n"; return 0; }
  done
  return 1
}
trap '[ -n "$slot" ] && rm -f "$slot/pid" && rmdir "$slot"' EXIT
trap '[ -z "${sweep:-}" ] || kill -TERM "$sweep" 2>/dev/null; exit 143' INT TERM
waited=0
# 🚦 `🗑️generated/browser-limit` caps the sweeps at once while another session needs the processor; without the file only the places count.
room() { [ "$(find "$slots" -mindepth 1 -maxdepth 1 -name '[0-9]*' | wc -l)" -lt "$(cat "$T/🗑️generated/browser-limit" 2>/dev/null || echo 9)" ]; }
until [ "$(free)" -gt 50 ] && room && take; do
  [ "$waited" -lt 7200 ] || { echo "REFUSED: no free place or too little memory for two hours"; exit 3; }
  sleep 5
  waited=$((waited + 5))
done
site() {
  html=$(curl -fsS "$PDF_PANE_URL") || return 1
  [ -n "$html" ] || return 1
  printf '%s' "$html" | shasum | cut -c1-12
}
before=$(free)
served=$(site) || { echo "The static site is unreachable" >&2; exit 2; }
log="$T/🗑️generated/$name.log"
# 🤝 One browser at a time across the PDF and the note session: their lock, lower priority first (theirs 0 to 4, ours `PDF_BROWSER_PRIORITY`, normally 3).
shared="$(ls "$T"/../../../🌙️12/☀️23/NOTE-INFINITE-CANVAS-PRODUCTION-READY/*browser-turn.sh 2>/dev/null | head -1)"
if [ -f "$shared" ]; then set -- sh "$shared" "${PDF_BROWSER_PRIORITY:-3}" "pdf-$name" repo "$T/$script.ts" "$@"; else set -- repo "$T/$script.ts" "$@"; fi
PDF_JOURNEY_OUT="$name" "$@" >"$log" 2>&1 &
sweep=$!
while kill -0 "$sweep" 2>/dev/null; do
  now=$(free)
  if [ "$now" -lt 22 ]; then
    echo "PAUSED: ${now}% memory free, sweep stopped"
    kill -TERM "$sweep" 2>/dev/null
    break
  fi
  sleep 5
done
wait "$sweep"
status=$?
sweep=
echo "exit $status (waited ${waited}s, memory free before: ${before}%, after: $(free)%, site ${served})"
if [ "$(site)" != "$served" ]; then
  echo "SITE CHANGED during this stage: repeat it" >&2
  [ "$status" -ne 0 ] || status=4
fi
grep -E '^(PASS|FAIL|TIMING)' "$log" | awk '!seen[$0]++'
exit "$status"
