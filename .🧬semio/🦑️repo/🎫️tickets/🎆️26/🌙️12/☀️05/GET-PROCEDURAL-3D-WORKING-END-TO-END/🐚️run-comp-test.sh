#!/bin/sh
# usage: run-comp-test.sh LOGNAME
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END"
G="$T/🗑️generated"
n=0
while [ $n -lt 120 ]; do
  used=$(sysctl -n vm.swapusage | sed -E 's/.*used = ([0-9]+)\..*/\1/')
  [ "$used" -le 1800 ] && break
  n=$((n+1)); sleep 10
done
cd "/Users/ueli/Documents/semio/✏️s/🧑‍💻dev/🧩️composition" || exit 1
repo cargo --store=shared --configuration=prototype --parallelism=2 -- test -p semio-s-composition-laws --no-fail-fast --test generation3d-example-geometry --test generation3d-incremental-eval --test generation3d-app-laws-viewer --test generation3d-app-laws-viewer-eval-chain --test generation3d-app-laws-viewer-preview-eval --test generation3d-app-laws-editor-modes --test generation3d-app-laws-editor-structure --test generation3d-app-laws-editor-commands --test generation3d-app-laws-editor-unit --test generation3d-app-laws-editor-unit-mesh --test generation3d-app-laws-editor-surface > "$G/$1.log" 2>&1
echo exit=$? >> "$G/$1.log"
