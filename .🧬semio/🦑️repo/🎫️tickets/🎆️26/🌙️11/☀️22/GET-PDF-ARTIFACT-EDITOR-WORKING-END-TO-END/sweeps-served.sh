#!/bin/sh
# 🧹️ Runs the PDF browser sweeps one after another against a served editor.
# usage, from the repo root: PDF_PANE_URL=<address> sh sweeps-served.sh <tag> [script ...]
export SEMIO_REPO_SELF_REINSTALL=off
T=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
tag=$1
shift
export SEMIO_MACHINE_STATE_DIRECTORY="${SEMIO_MACHINE_STATE_DIRECTORY:-$HOME/Library/Caches/semio/state/3f08bbea}" SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}"
export PDF_JOURNEY_FIXTURES="${PDF_JOURNEY_FIXTURES:-$T/🗑️generated/fixtures}"
venv="$T/🗑️generated/oracle-venv/bin/python"
[ -z "${PDF_ACCEPTANCE_PYTHON:-}" ] && [ -x "$venv" ] && export PDF_ACCEPTANCE_PYTHON="$venv"
[ $# -gt 0 ] || set -- persistence removal batch2 timings wave3 experience content annotations document views-history controls production
both() { for name in "$@"; do printf '%s-en %s-de ' "$name" "$name"; done; }
for script in "$@"; do
  case $script in
    document) steps=$(both docA invalid inline transfer export-command large fixtures encrypt remove-encryption) ;;
    views-history) steps="$(both view obj deti rev pal det tedit-new tedit-overwrite tedit-back history-filter history-withdraw history-replay hedit undo-rail undo-keys fail) cancel cancel-de shell ckpt ckpt-de" ;;
    *) steps= ;;
  esac
  log="$T/🗑️generated/$tag-$script.log"
  echo "== $script"
  PDF_JOURNEY_OUT="$tag-$script" repo "$T/sweep-$script.ts" $steps >"$log" 2>&1
  echo "exit $?"
  grep -c '^PASS' "$log"
  grep '^FAIL' "$log"
done
