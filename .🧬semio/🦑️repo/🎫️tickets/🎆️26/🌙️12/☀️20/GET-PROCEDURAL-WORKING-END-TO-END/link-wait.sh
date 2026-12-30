#!/bin/bash
# 🔗️ Builds one component group and lets the memory broker queue its final link: idle graph service stopped, no kill at a refused growth (a build in its own lane waits without a limit since 25 Dec, unitLocksSharedV1). Replaces link-once.sh. Usage: [MEMORY=<base grant MB>] link-wait.sh <log> <component>...
set -u
ticket="$(cd "$(dirname "$0")" && pwd)"; cd "$ticket/../../../../../../.." || exit 1
log="$1"
crate="$2"; case "$crate" in procedural|flow|playbook) crate="semio-hub-$crate-component" ;; flow-extension-*) crate="semio-s-plugin-flow-${crate#flow-extension-}-component" ;; playbook-module-procedural) crate="semio-s-plugin-playbook-procedural-component" ;; esac
python3 "$ticket/swap-lane.py" "$crate" "$ticket/🗑️generated/groups-done"
rm -rf "$HOME"/.l/3f08/x/p-16c1dec9/m/components/stages/transpile/*
[ -n "${KEEP_SERVICE:-}" ] || repo service host stop > /dev/null 2>&1
MEMORY="${MEMORY:-1664}" ATTEMPTS="${ATTEMPTS:-3}" bash "$ticket/describe-group.sh" "$@"; status=$?
echo "PEAK $(grep -oE 'grant grew to [0-9]+ MB' "$log" | grep -oE '[0-9]+' | sort -n | tail -1) MB"
exit $status
