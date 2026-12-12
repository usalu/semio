#!/bin/sh
T="$1"; G="$T/🗑️generated"
repo capacity run --memory=7000 -- repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-cad-cad-editor --lib conflict_history_edits_end_to_end > "$G/ui-other-cad.log" 2>&1
echo "cad-conflict exit=$? $(grep -h 'test result:' "$G/ui-other-cad.log" | tail -1)" >> "$G/ui-one-summary.txt"
