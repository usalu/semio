#!/bin/sh
# Runs each CAD test-file batch sequentially through repo test-file (a real run, not --dry-run); one log per batch in 🗑️generated.
ROOT=/Users/ueli/Documents/semio
T="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END"
G="$T/🗑️generated"
cd "$ROOT" || exit 1
for b in "$G"/cad-batch-*; do
  n="${b##*cad-batch-}"
  files=$(cat "$b")
  set -f
  IFS='
'
  set -- $files
  unset IFS
  repo test-file -- "$@" > "$G/test-batch-$n.log" 2>&1
  echo "$?" > "$G/test-batch-$n.exit"
  set +f
  shift $#
done
echo done > "$G/test-all.done"
