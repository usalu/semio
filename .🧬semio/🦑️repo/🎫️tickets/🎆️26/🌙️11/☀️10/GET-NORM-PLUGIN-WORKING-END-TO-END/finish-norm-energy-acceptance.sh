#!/bin/sh
set -u
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$ticket/../../../../../../.." && pwd)
generated="$ticket/🗑️generated"
pid=$(cat "$generated/preview-energy-release-lean-link-3.pid")
while kill -0 "$pid" 2>/dev/null; do sleep 10; done
if grep -aq '^error: Native build failed' "$generated/preview-energy-release-lean-link-3.log"; then echo "Energy release build failed; acceptance not started"; exit 1; fi
cd "$root" || exit 1
NORM_ACCEPTANCE_PRESTARTED_LEAN=codex-dec4-norm-authority-cohort-release-lean \
NORM_ACCEPTANCE_PREBUILT_PROTOTYPE=codex-dec4-norm-authority-prototype-preview \
exec repo tools exec --light python -- "$ticket/run-norm-cohort-acceptance.py" "$ticket" codex-dec4-structural-authority-joint "preview-energy-acceptance-$(date +%H%M%S)"
