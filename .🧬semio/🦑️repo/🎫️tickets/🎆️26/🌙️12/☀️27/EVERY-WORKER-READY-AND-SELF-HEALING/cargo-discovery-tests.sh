#!/bin/zsh
export SEMIO_REPO_CHANGES=off
export SEMIO_LAND_RUST_REMOTE=never
export SEMIO_LAND_REMOTE=never
# Test and types of cargo-discovery-error-2-stage, joined anew right before from live.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
T="${0:A:h}"; python3 -I "$T/cargo-discovery-rebase.py" || exit 2
C="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching"; S="$HOME/.local/share/semio/cargo-discovery-error-2-stage"
python3 -I "$T/banned-check.py" "$C/🦀️cargo/🧪️tests/discovery.test.ts" || exit 3
python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" cargo-discovery-error-2-stage nice -n 15 repo stage test "$S" --language en -- "$C/🦀️cargo/🧪️tests/discovery.test.ts"; a=$?
zsh "$T/stage-types.sh" cargo-discovery-error-2-stage; b=$?
echo "cargo discovery tests exit $a, types exit $b"; [ $a -eq 0 ] && [ $b -eq 0 ]
