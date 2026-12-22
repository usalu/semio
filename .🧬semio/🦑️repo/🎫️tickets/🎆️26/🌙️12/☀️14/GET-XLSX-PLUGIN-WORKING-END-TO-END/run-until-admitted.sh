#!/bin/sh
# 🔂️ Repeats a runner under `repo capacity run` until its suite started, because the gate gives up when the host cannot provide the memory for 180 s. Usage: run-until-admitted.sh <status file> <runner script>
status=$1; runner=$2
while :; do
  sh "$runner"
  code=$?
  grep -q '^SUITE .* START' "$status" && exit $code
  echo "NOT ADMITTED (exit $code) $(date +%T), trying again"
  sleep 20
done
