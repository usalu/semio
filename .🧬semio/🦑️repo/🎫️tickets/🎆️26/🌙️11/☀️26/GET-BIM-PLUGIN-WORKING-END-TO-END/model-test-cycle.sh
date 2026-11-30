#!/bin/sh
# One model workspace test cycle: log to the ticket root, summary to model-test-latest.md. Usage: model-test-cycle.sh <cycle> [bless]
ROOT=/Users/ueli/Documents/semio
T="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END"
N="$1"; L="$T/model-test-cycle.log"; START=$(date "+%m-%d %H:%M")
cd "$ROOT/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model" || exit 2
if [ "$2" = bless ]; then export BIM_BLESS=1; fi
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --workspace --no-fail-fast -j 3 > "$L" 2>&1
CODE=$?
{
  echo "# 🧪 Model Workspace Test Cycle $N"
  echo
  echo "- started: $START, ended: $(date "+%m-%d %H:%M"), bless: ${BIM_BLESS:-0}"
  echo "- exit: $CODE"
  echo "- ok binaries: $(grep -c '^test result: ok' "$L"), failed binaries: $(grep -c '^test result: FAILED' "$L"), failed tests: $(grep -c ' \.\.\. FAILED$' "$L")"
  echo
  echo "## Compile errors"
  echo '```'
  grep -n -A6 '^error\(\[E[0-9]*\]\)\{0,1\}:' "$L" | grep -v 'test failed, to rerun' | cut -c1-300 | head -120
  echo '```'
  echo
  echo "## Infrastructure"
  echo '```'
  grep -n -i 'No space left\|warden\|broker closed\|Jobserver\|overflowed its stack\|SIGKILL\|signal: ' "$L" | cut -c1-240 | head -30
  echo '```'
  echo
  echo "## Failures"
  awk '
  /^error: test failed, to rerun pass/ {sub(/.*pass `-p semio-s-artifact-bim-model-/,"### "); sub(/ --lib`/,""); print; for(i=0;i<n;i++) print buf[i]; n=0; next}
  /panicked at/ {name=$0; sub(/^thread ./,"",name); sub(/. \([0-9]+\) panicked at.*/,"",name); loc=$0; sub(/.*panicked at /,"",loc); sub(/.*🪞️mirror\/[.\/]*/,"",loc); getline msg; buf[n++]="- `" name "` at " substr(loc,1,140) " :: " substr(msg,1,260)}
  ' "$L"
} > "$T/model-test-latest.md"
exit $CODE
