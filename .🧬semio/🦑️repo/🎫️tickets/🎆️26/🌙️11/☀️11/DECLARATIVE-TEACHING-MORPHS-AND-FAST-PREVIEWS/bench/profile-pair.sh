#!/usr/bin/env bash
# Usage: profile-pair.sh <script> <scene>: stack-sampled runs up to the first play of the snapshot and of the live tree (preview), concurrently, labels prof-base / prof-live.
set -u
T="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOT="$(cd "$T/../../../../../../.." && pwd)"
cd "$ROOT" || exit 2
repo capacity run --memory=2500 -- bash "$T/bench/run-mac-bench.sh" base prof-base "$1" "$2" --quality l --fps 15 --stop-after-plays 1 > "$T/🗑️generated/prof-base.out" 2>&1 &
repo capacity run --memory=3500 -- bash "$T/bench/run-mac-bench.sh" live prof-live "$1" "$2" --profile preview --resolution 854,480 --fps 15 --stop-after-plays 1 > "$T/🗑️generated/prof-live.out" 2>&1 &
wait
