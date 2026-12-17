#!/usr/bin/env bash
# 🛟 Ends one named test run of this ticket when free swap gets low, so the official build keeps its memory.
# Usage: yield-to-official.sh <text in the run's cargo command> <official log> <step name> <swap floor MB>
run=$1; log=$2; step=$3; floor=$4
passed() { sed 's/\x1b\[[0-9;]*m//g' "$log" | grep -aq "^✔.*$step"; }
while ! passed; do
  swap=$(awk '/SwapFree/{print int($2/1024)}' /proc/meminfo)
  if [ "$swap" -lt "$floor" ]; then
    for proc in /proc/[0-9]*; do
      [ "$(readlink "$proc/exe" | sed 's#.*/##')" = cargo ] || continue
      tr '\0' ' ' < "$proc/cmdline" | grep -qF -- "$run" && kill -TERM "${proc#/proc/}" && echo "$(date +%T) swap $swap MB: ended ${proc#/proc/}"
    done
    exit 0
  fi
  sleep 2
done
echo "$(date +%T) $step passed"
