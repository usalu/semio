#!/bin/sh
# 🚦 Keeps the release run's graph plan from starving: while the run waits more than 120 s for a slice worker, stops the fleet readiness `run-many` and the full-graph slice worker that holds the only slot; while it waits more than 120 s for a previous graph service generation, stops that generation's process tree. Logs every action.
# Usage: sh slice-yield-guard.sh <build-log-directory> <log-file>
set -u
DIR=$1
LOG=$2
waited_generation=0
tree() { for c in $(pgrep -P "$1"); do tree "$c"; echo "$c"; done; }
while :; do
  build=$(ls -t "$DIR"/build-*.log 2>/dev/null | grep -v attempts | head -1)
  last=$( [ -n "$build" ] && tail -n 1 "$build" | sed 's/\x1b\[[0-9;]*m//g')
  if echo "$last" | grep -qE "Reading the project graph slice \(([2-9][0-9]{2}|1[2-9][0-9]|[0-9]{4,}) s\): waiting for a free slice worker"; then
    stage=$(ps -axo pid=,args= | grep -a "run-many --projects=@semio-tech/norm-din4108" | grep -av grep | awk '{print $1}' | tr '\n' ' ')
    worker=$(ps -axo pid=,rss=,args= | grep -a -- "bun -- " | grep -av grep | awk '$2>1000000{print $1}' | tr '\n' ' ')
    for p in $stage $worker; do kill -KILL "$p" 2>/dev/null; done
    echo "$(date +%FT%T) yielded stage=[$stage] worker=[$worker]" >> "$LOG"
  fi
  generation=$(echo "$last" | sed -n 's/.*waiting for the previous service generation (pid \([0-9]*\)).*/\1/p')
  if [ -n "$generation" ]; then
    waited_generation=$((waited_generation + 30))
    if [ "$waited_generation" -ge 120 ]; then
      victims="$(tree "$generation" | tr '\n' ' ')$generation"
      for p in $victims; do kill -KILL "$p" 2>/dev/null; done
      echo "$(date +%FT%T) retired previous generation [$victims]" >> "$LOG"
      waited_generation=0
    fi
  else
    waited_generation=0
  fi
  sleep 30
done
