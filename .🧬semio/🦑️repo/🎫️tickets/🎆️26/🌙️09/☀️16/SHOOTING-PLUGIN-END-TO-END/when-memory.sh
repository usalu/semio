#!/bin/sh
# ⏳️ Runs a script of this ticket again until the machine admits its memory; any other failure ends it. Usage (repo root): sh <this file> <script> [arguments]
T="$(cd "$(dirname "$0")" && pwd)"; script="$1"; shift
out="$T/🗑️generated/$(basename "$script" .sh).out"
while :; do
  sh "$T/$script" "$@" > "$out" 2>&1; code=$?
  grep -qa "Capacity execution failed" "$out" || exit $code
  sleep 30
done
