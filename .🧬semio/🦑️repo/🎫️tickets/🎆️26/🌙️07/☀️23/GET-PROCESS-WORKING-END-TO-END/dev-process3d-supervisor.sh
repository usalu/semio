#!/bin/sh
# Relaunches the canonical Process3D dev command until the launcher stays up (builds resume from cached units).
cd /Users/ueli/Documents/semio || exit 1
export SEMIO_LANGUAGE=en
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/🗑️generated"
n=0
while [ $n -lt 12 ]; do
  n=$((n+1))
  echo "[supervisor] attempt $n (retained 2048 MB, plain route) $(date)" >> "$G/dev-process3d-supervisor.log"
  repo capacity run --memory=2048 -- repo ./📜️script.ts dev playground process3d react prototype > "$G/dev-process3d-2026-12-04.log" 2>&1
  echo "[supervisor] exit $? $(date)" >> "$G/dev-process3d-supervisor.log"
  cp "$G/dev-process3d-2026-12-04.log" "$G/dev-process3d-2026-12-04-supervised-b$n.log"
  sleep 30
done
