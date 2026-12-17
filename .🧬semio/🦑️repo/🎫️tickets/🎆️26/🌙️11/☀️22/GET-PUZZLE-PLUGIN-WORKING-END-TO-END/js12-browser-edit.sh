#!/usr/bin/env bash
# 🧭️ Edit, undo and redo of the Puzzle 2D, 3D and 5D editors in a real Chromium through the projects' own browser targets.
# Each target depends on `@semio-tech/framework-os-dev:activate-puzzleNd-react-prototype`, starts the dev serve (:6012/:6013/:6014),
# drives pointer, palette and the undo/redo chords, checks the console and stops the serve.
# Needs the browser wasm package (`repo run @semio-tech/puzzle-plugin:wasm`) and the activated plugin modules; run only after the core build.
# Usage: js12-browser-edit.sh [out-dir]
set -u
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
export SEMIO_LANGUAGE=en
out="${1:-$(dirname "$0")/🗑️generated/js12-browser}"
mkdir -p "$out"
status=0
run() { label="$1"; shift; repo run "$@" > "$out/js12-time-travel-$label.log" 2>&1 || status=1; }
run 2d @semio-tech/puzzle-2d-rs:test-browser-time-travel -- --out "$out" --only 1,2,3,4,5,6
run 3d @semio-tech/puzzle-3d-rs:test-browser-lifecycle -- --out "$out"
run 5d @semio-tech/puzzle-5d-react:verify-lifecycle -- --out "$out"
exit $status
