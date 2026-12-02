#!/bin/zsh
# 🦊️ Runs one browser scenario (admitted through `repo capacity run`, one headless Firefox peaks near 2.5 GB) against the served Process 3D app on its own BiDi port, Firefox profile and output tag; writes $TAG-out.txt ("fin <status>"), $TAG-report.json, $TAG.png and $TAG.status.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; G=$T/🗑️generated
B=/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
cd /Users/ueli/Documents/semio; mkdir -p $G
export TAG=${TAG:-forest} BIDI_PORT=${BIDI_PORT:-9433} SCENARIO=${SCENARIO:-process-forest-render.json}
export HUB_RECEIPT=${HUB_RECEIPT:-/Users/ueli/Documents/semio/.cache/b/p/m/browser/prototype/modules/🏭️process/🧾️receipt.json}
export ROBOTIC_RECEIPT=${ROBOTIC_RECEIPT:-/Users/ueli/Documents/semio/.cache/b/p/m/browser/prototype/modules/🤖️process-extension-robotic/🧾️receipt.json}
rm -f $G/$TAG-out.txt $G/$TAG-report.json $G/$TAG.png $G/$TAG.status $G/$TAG-live.txt
[ -n "$LIGHT" ] && export FF_PREFS="$(cat $T/light-prefs.js)"
if [ -n "$PRELOAD_FILE" ]; then export PRELOAD="$(cat $T/$PRELOAD_FILE)"; else export PRELOAD='() => { window.__ctx = []; for (const t of ["webglcontextlost","webglcontextrestored","webglcontextcreationerror"]) document.addEventListener(t, e => window.__ctx.push([t, Math.round(performance.now())]), true); }'; fi
export STEPS="$(cat $T/$SCENARIO)"
source "$T/wait-for-terminal.zsh"
terminal_file="$G/$TAG-guarded.status"
runner=
trap 'if [ -n "$runner" ]; then kill -TERM "$runner" 2>/dev/null; fi; echo 143 > "$G/$TAG.status"; exit 143' TERM INT
run_scenario() {
for attempt in 1 2 3 4 5 6; do
  if lsof -nP -iTCP:$BIDI_PORT -sTCP:LISTEN >/dev/null 2>&1; then
    echo "BiDi port $BIDI_PORT is occupied" > "$G/$TAG-out.txt"
    s=3
    break
  fi
  rm -f -- "$terminal_file"
  [ "$BROWSER_RETRY_PREVIEW" = "1" ] && rm -f -- "$G/$TAG-preview-metadata.json"
  SEMIO_ADMISSION_STATUS_FILE="$terminal_file" LIVE_LOG="$G/$TAG-live.txt" python3 "$T/guard-admitted-command.py" repo capacity run --memory=${BROWSER_MEMORY:-2600} --cpu=1 -- "$B" "$T/verify-process-firefox-bidi.ts" > "$G/$TAG-out.txt" 2>&1 &
  runner=$!
  wait_for_terminal "$runner" "$terminal_file"; s=$?
  runner=
  grep -q "capacity.wait-cancelled\|firefox exited early code=null signal=SIGKILL" $G/$TAG-out.txt || break
  echo "attempt $attempt cancelled by capacity/memory guard, retry" >> $G/$TAG-attempts.txt; sleep 60
done
}
run_scenario
if [ "$BROWSER_RETRY_PREVIEW" = "1" ] && [ "$s" -ne 0 ]; then
  if PYTHONDONTWRITEBYTECODE=1 python3 "$T/preview-retry-control.py" "$G" "$TAG" >> "$G/$TAG-attempts.txt" 2>&1; then
    echo "retrying once after confirmed preview suspension" >> "$G/$TAG-attempts.txt"
    run_scenario
  fi
fi
 echo "fin $s" >> $G/$TAG-out.txt; echo $s > $G/$TAG.status; exit $s
