#!/bin/sh
# usage: fleet-rust-run.sh <name> <rust test file> [minutes]   (run from the checkout root)
# Kept for callers of the old loop: delegates to one-fleet-run.py, which limits all agents to two runs at a time.
exec python3 "$(dirname "$0")/one-fleet-run.py" --minutes="${3:-40}" --seconds=1800 test-file --json -- "$2"
