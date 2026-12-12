#!/bin/sh
# runs every editor test target one at a time; logs and a summary in 🗑️generated
T="$1"; G="$T/🗑️generated"; : > "$G/ui-test-summary.txt"
for t in --lib process3d_piece_actions process3d_panels_artifact process3d_interaction_behavior process3d_panels_inspection process3d_panels_catalogue process3d_panels_workshop process3d_example_archive_door process3d_history_archive_door process3d_undo_latency original_host_configuration process3d_production_and_clipboard process3d_operation_progress process3d_stock_edit process3d_presence process3d_responsive process3d_tutorial; do
  case "$t" in --lib) arg="--lib"; name=lib;; *) arg="--test $t"; name="$t";; esac
  repo capacity run --memory=7000 -- repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-process-process3d-editor $arg > "$G/ui-test-$name.log" 2>&1
  echo "$name exit=$? $(grep -h '^test result\|test result:' "$G/ui-test-$name.log" | tail -1)" >> "$G/ui-test-summary.txt"
done
echo done >> "$G/ui-test-summary.txt"
