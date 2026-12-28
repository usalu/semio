#!/bin/sh
# The tests and the typecheck of ~/.local/share/semio/mesh-read-parts-stage, for the shared queue.
# 🕸️mesh/🧪️tests/🟦️.ts runs `collect`, but only below its own temporary folders (read, see mesh-read-parts.md).
# The three files that load the replica's start program or a copy of it run by mesh-read-parts-entry-tests.sh, only on main's word.
# Banned and never listed: 📚️library/🏗️build/🚢️fleet-status/🧪️tests/🟦️.ts.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
S="$HOME/.local/share/semio/mesh-read-parts-stage"
R="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica"
M="$R/🧷️sidecars/🕸️mesh"
L="$M/🧺️lost/🧪️tests"
# The gate-version test exists only in the newer copy of the stage.
V="$M/🧪️tests/🔢️gate-version.test.ts"
[ -f "$S/tree/$V" ] || V=""
# Never run: 🧹️build-outputs/🧪️tests/🟦️.ts and 🚨️emergency/🧪️tests/🟦️.ts; they collect with made-up low space and can reach the real tmutil (lean-builds, 27 Dec 19:46). The first is only type-checked.
B="$M/🧹️build-outputs/🧪️tests/🟦️.ts"
python3 -I "$(dirname "$0")/banned-check.py" "$L/🧩️parts.test.ts" "$L/🟦️.ts" "$L/🗃️rounds.test.ts" "$L/🗃️legacy.test.ts" "$M/🧪️tests/🗂️partitions.test.ts" "$M/🧪️tests/🔁️reinstall.test.ts" ${V:+"$V"} || exit 75
nice -n 15 repo stage test "$S" -- "$L/🧩️parts.test.ts" "$L/🟦️.ts" "$L/🗃️rounds.test.ts" "$L/🗃️legacy.test.ts" "$M/🧪️tests/🗂️partitions.test.ts" "$M/🧪️tests/🔁️reinstall.test.ts" ${V:+"$V"}
tests=$?
nice -n 15 repo stage typecheck "$S" -- "$M/🧪️tests/🗂️partitions.test.ts" "$M/🧪️tests/🔁️reinstall.test.ts" "$L/🧩️parts.test.ts" "$L/🟦️.ts" "$M/🧺️lost/🟨️.d.mts" "$M/🟨️.d.mts" "$B" ${V:+"$V"}
types=$?
echo "tests exit $tests, typecheck exit $types"
[ "$tests" -eq 0 ] && [ "$types" -eq 0 ]
