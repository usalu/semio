#!/bin/sh
# BANNED since 27 Dec 20:07 (lean-builds): 🕸️mesh/🧪️tests/🟦️.ts can call the real `tmutil thinlocalsnapshots /`. This script refuses until its safe text is on live and in the stage.
echo "banned: mesh/tests can reach the real tmutil / gesperrt: mesh/tests kann das echte tmutil erreichen"; exit 75
# The three tests that load the replica's start program or a copy of it, of ~/.local/share/semio/mesh-read-parts-stage, for the shared queue.
# 🕸️mesh/🧪️tests/🟦️.ts runs `collect`, but only below its own temporary folders (read, see mesh-read-parts.md).
# Only on the main session's word: its rule of 27 December forbids to import, load or start an entry program of the replica for a check.
# Banned and never listed: 📚️library/🏗️build/🚢️fleet-status/🧪️tests/🟦️.ts.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
S="$HOME/.local/share/semio/mesh-read-parts-stage"
R="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica"
M="$R/🧷️sidecars/🕸️mesh"
L="$M/🧺️lost/🧪️tests"
nice -n 15 repo stage test "$S" -- "$M/🧪️tests/🟦️.ts" "$R/🥾️entry/🧪️tests/🛟️restore-gate/🟦️.test.ts" "$R/🥾️entry/🧪️tests/🚪️gate.ts"
