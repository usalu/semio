#!/usr/bin/env bash
T="$(cd "$(dirname "$0")" && pwd)"; cd "$(git -C "$T" rev-parse --show-toplevel)"
g="$T/🗑️generated"; out="$g/browser-linked-t3tzf96j"; board="$g/🏗️nakagin-capsule-tower-painted.json"
m() { label=$1; shift; repo capacity run --memory=2350 --cpu=1 -- repo tools exec --light "$@" > "$g/js12-chain-$label.log" 2>&1; echo "$label exit $?" >> "$g/js12-chain-summary.log"; }
m smoke node -- "$T/ui-wasm-smoke.mjs" "$out/package" "$board"
m delivery node -- --experimental-strip-types "$T/probe-puzzle-wasm-delivery.ts" "$out/package" "$out/bundle" --stories
m factories node -- --experimental-strip-types "$T/probe-puzzle-board-factories.ts" "$out/bundle" "$board"
