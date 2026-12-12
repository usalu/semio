#!/usr/bin/env bash
# Runs the full 2D then 3D matrix against the production-React servers; samples CPU load every 60 s into load.log.
cd "$(dirname "$0")" || exit 2
O="../🗑️generated/fx-run"; mkdir -p "$O"
( while :; do echo "$(date +%H:%M:%S) cpu=$(powershell -NoProfile -c "[int](Get-Counter '\Processor(_Total)\% Processor Time').CounterSamples.CookedValue" | tr -d '\r') cargo_rustc=$(powershell -NoProfile -c "(Get-Process cargo,rustc -ErrorAction SilentlyContinue | Measure-Object).Count" | tr -d '\r')" >> "$O/load.log"; sleep 60; done ) &
LOAD=$!
node run.mjs 2d --out "$O/2d" > "$O/2d.log" 2>&1
node run.mjs 3d --out "$O/3d" > "$O/3d.log" 2>&1
kill $LOAD
echo done > "$O/done.flag"
