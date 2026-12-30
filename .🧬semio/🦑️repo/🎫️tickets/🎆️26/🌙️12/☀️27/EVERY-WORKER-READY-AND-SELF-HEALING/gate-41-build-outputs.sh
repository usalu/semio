#!/bin/sh
export SEMIO_LAND_RUST_REMOTE=never
export SEMIO_LAND_REMOTE=never
# The build-outputs test of gate 41, allowed by the main session (28 December) on the hub only, through `repo stage test`; notes the pid of the real mesh service before and after.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_TEST_FILE_OFFLOAD=never
S="$HOME/.local/share/semio/mesh-41-CHECK-ONLY-stage"; M="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh"
[ "$(hostname -s | tr 'A-Z' 'a-z')" != "" ] && grep -q '"originId": *"g1-server"' .cache/f/machine.json || { echo "not the hub"; exit 3; }
grep -q 'stubLaunchctl(' "$S/tree/$M/🧪️tests/🟦️.ts" || { echo "no stand-in"; exit 3; }
pid() { launchctl print "gui/$(id -u)/tech.semio.fleet.mesh" 2>/dev/null | awk '$1=="pid"{print $3}'; }
b=$(pid); echo "mesh pid before $b"
nice -n 15 repo stage test "$S" --language en -- "$M/🧹️build-outputs/🧪️tests/🟦️.ts"; a=$?
echo "mesh pid after $(pid)"; echo "build-outputs exit $a"; exit $a
