#!/bin/sh
# The one booked run of the lane-wait ledger route: Rust holder twin and repo cargo client in the clone, then the killed-holder case.
set -u
clone=/private/tmp/claude-501/s/630522798485/scratchpad/rust-t
here=$(cd "$(dirname "$0")" && pwd)
cd /Users/ueli/Documents/semio || exit 1
SEMIO_REMOTE_CACHE_UPLOAD=false SEMIO_FLEET_FETCH=off repo cargo --store=shared --configuration=prototype -- test --no-fail-fast --manifest-path "$clone/Cargo.toml" -p semio-framework-capacity-ledger -p semio-framework-repo-cli --lib --bins -- lane_wait lent_memory rule_equals tree_walk children_are_asked
rust=$?
sh "$here/killed-holder-growth.sh"
killed=$?
echo "rust tests: $rust, killed holder: $killed"
[ "$rust" -eq 0 ] && [ "$killed" -eq 0 ]
