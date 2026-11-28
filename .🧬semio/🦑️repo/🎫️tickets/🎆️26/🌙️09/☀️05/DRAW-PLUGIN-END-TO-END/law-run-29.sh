#!/bin/sh
cd "$(dirname "$0")/../../../../../../.."
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated"
repo capacity run --memory=4000 --cpu=2 --jobs=1 -- repo cargo --store=shared test -p semio-framework-job -p semio-s-artifact-draw-drawing-editor-tests --lib -- --nocapture clock_stride regressed_clock demo_then_blank_example_load > "$G/law-run-29.log" 2>&1
echo "exit $?" >> "$G/law-run-29.log"
