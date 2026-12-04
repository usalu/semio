#!/bin/sh
# 🚑️ Restages, restarts 6020 and runs the CAD journeys (en, de) under repo capacity.
# Usage: stage-all.sh [--split]   (summary in the digest-specific journey output)
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd); root=$(CDPATH= cd -- "$here/../../../../../../.." && pwd); cd "$root"
if [ "${1:-}" != --granted ]; then
  if [ "${1:-}" = --split ]; then
    repo capacity run --lang=en --memory="${CAD_STAGE_PROVISION_MB:-2048}" --cpu=1 -- sh "$here/native-provision.sh" || exit $?
    exec repo capacity run --lang=en --memory="${CAD_STAGE_MB:-2560}" --cpu=2 -- sh "$here/stage-all.sh" --granted --already-staged
  fi
  exec repo capacity run --lang=en --memory="${CAD_STAGE_MB:-3072}" --cpu=2 -- sh "$here/stage-all.sh" --granted
fi
BUN=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
old=$(cat "$here/🗑️generated/serve.pid" 2>/dev/null); [ -n "$old" ] && ps -p "$old" -o command= | grep -q serve-cad-native && kill "$old" && sleep 3
if [ "${2:-}" != --already-staged ]; then sh "$here/native-provision.sh" || exit $?; fi
log="$here/🗑️generated/serve.log"
: > "$log" || exit $?
CAD_ACCEPTANCE_FROZEN=1 S_OS_PORT=6020 nohup "$BUN" "$here/serve-cad-native.ts" > "$log" 2>&1 &
server=$!
echo "$server" > "$here/🗑️generated/serve.pid"
trap 'kill "$server" 2>/dev/null || true' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
i=0
until grep -Fq 'Cad dev host ready on http://127.0.0.1:6020/' "$log"; do
  kill -0 "$server" 2>/dev/null && [ "$i" -lt 80 ] || exit 1
  sleep 3; i=$((i+1))
done
kill -0 "$server" 2>/dev/null || exit 1
curl -fs -m 10 -o /dev/null -w "6020 %{http_code}\n" http://127.0.0.1:6020/ || exit $?
hub=$(shasum -a 256 "$here/🗑️generated/native-wasm/semio_hub_cad_component.wasm" | cut -c1-64)
test -n "$hub" || exit 3
export CAD_JOURNEY_OUTPUT=${CAD_JOURNEY_OUTPUT:-"$here/🗑️generated/all-journeys-$(printf '%.12s' "$hub")"}
mkdir -p "$CAD_JOURNEY_OUTPUT" || exit $?
verification="$CAD_JOURNEY_OUTPUT/served-component.txt"
verified=0
"$BUN" "$here/verify-served-cad.ts" http://127.0.0.1:6020/ "$hub" "$here/🗑️generated/native-stage/📐️cad/transpiled" > "$verification" 2>&1 || verified=$?
cat "$verification"
if [ "$verified" -ne 0 ]; then exit 3; fi
layout=0
repo tools exec --light python -- "$here/verify-cad-wasm-layout.py" "$here/🗑️generated/native-stage/📐️cad/transpiled/semio_hub_cad_component.core.wasm" "$root/.cargo/config.toml" > "$CAD_JOURNEY_OUTPUT/wasm-layout.txt" 2>&1 || layout=$?
cat "$CAD_JOURNEY_OUTPUT/wasm-layout.txt"
[ "$layout" -eq 0 ] || exit 3
echo "Serving CAD hub $hub"
descriptor=0
repo tools exec --light python -- "$here/check-staged-descriptors.py" > "$CAD_JOURNEY_OUTPUT/descriptor-parity.txt" 2>&1 || descriptor=$?
cat "$CAD_JOURNEY_OUTPUT/descriptor-parity.txt"
export CAD_ARCHIVE_PROBE=${CAD_ARCHIVE_PROBE:-1}
[ "${DEBUG:-}" != pw:browser ] || export CAD_BROWSER_LIFECYCLE_TRACE=1
child_result=0
example_result=0
if [ "${CAD_STAGE_CHILD_HISTORY_FIRST:-0}" = 1 ]; then
  CAD_FOLLOWUP_OUTPUT="$CAD_JOURNEY_OUTPUT/child-history" sh "$here/browser-followup.sh" --granted "$hub" child-history || child_result=$?
  printf 'isolated child History exit %s\n' "$child_result"
  CAD_FOLLOWUP_OUTPUT="$CAD_JOURNEY_OUTPUT/example-command" sh "$here/browser-followup.sh" --granted "$hub" example-command || example_result=$?
  printf 'isolated example command exit %s\n' "$example_result"
fi
result=0
sh "$here/run-journeys.sh" || result=$?
if rg -q '^cad-journey-io exit [1-9]' "$CAD_JOURNEY_OUTPUT/summary.txt"; then
  for scenario in io-obj io-step; do
    diagnostic=0
    followup="$CAD_JOURNEY_OUTPUT/isolated-$scenario"
    CAD_FOLLOWUP_OUTPUT="$followup" sh "$here/browser-followup.sh" --granted "$hub" "$scenario" > "$CAD_JOURNEY_OUTPUT/$scenario.txt" 2>&1 || diagnostic=$?
    report="$scenario.txt"
    if [ -f "$followup/$scenario.json" ]; then report="isolated-$scenario/$scenario.json"; fi
    printf 'isolated %s exit %s (%s)\n' "$scenario" "$diagnostic" "$report" >> "$CAD_JOURNEY_OUTPUT/summary.txt"
  done
fi
[ "$result" -eq 0 ] || exit "$result"
[ "$child_result" -eq 0 ] || exit "$child_result"
[ "$example_result" -eq 0 ] || exit "$example_result"
exit "$descriptor"
