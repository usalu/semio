#!/bin/sh
# 🥇️ The order of the sweeps against the first static site, shortest and most telling first. Stop it at any point; every stage keeps its own evidence.
# usage, from the repo root: PDF_PANE_URL=<static site> sh run-first.sh <tag> [first stage number]
export SEMIO_REPO_SELF_REINSTALL=off
T=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
tag=$1
from=${2:-1}
export SEMIO_MACHINE_STATE_DIRECTORY="${SEMIO_MACHINE_STATE_DIRECTORY:-$HOME/Library/Caches/semio/state/3f08bbea}" SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}"
export PDF_JOURNEY_FIXTURES="${PDF_JOURNEY_FIXTURES:-$T/🗑️generated/fixtures}"
venv="$T/🗑️generated/oracle-venv/bin/python"
[ -z "${PDF_ACCEPTANCE_PYTHON:-}" ] && [ -x "$venv" ] && export PDF_ACCEPTANCE_PYTHON="$venv"
# The first site holds old PDF modules whose save traces are expected.
export PDF_JOURNEY_NOISE="${PDF_JOURNEY_NOISE-DEBUGREFUSE}"
stage=0
run() {
  script=$1
  shift
  stage=$((stage + 1))
  [ "$stage" -ge "$from" ] || return 0
  log="$T/🗑️generated/$tag-$stage.log"
  echo "== $stage $script $*"
  PDF_JOURNEY_OUT="$tag-$stage" repo "$T/$script.ts" "$@" >"$log" 2>&1
  echo "exit $?"
  grep -c '^PASS' "$log"
  grep -E '^(FAIL|TIMING)' "$log"
}
run sweep-persistence local-en reload-en
run sweep-persistence library-en corrupt-en stale-en tabs-en
run sweep-removal picture-en redaction-en
run sweep-timings small
run sweep-batch2 selection-en ink-en crop-en stamps-en labels-en font-en signatures-en
run sweep-batch2 spread-en present-en menu-en shortcuts-en
run pdf-pane-journey details-en a11y-en
run sweep-experience timings-en dark-en phone-en tablet-en keyboard-en export-en password-en redaction-en navigation-en textedit-en pointer-en
run sweep-timings long images
run sweep-persistence local-de reload-de library-de corrupt-de stale-de tabs-de
run sweep-removal picture-de redaction-de
run sweep-batch2 selection-de ink-de crop-de stamps-de labels-de font-de signatures-de spread-de present-de menu-de shortcuts-de
run sweep-experience timings-de dark-de phone-de tablet-de keyboard-de export-de password-de redaction-de navigation-de textedit-de pointer-de
