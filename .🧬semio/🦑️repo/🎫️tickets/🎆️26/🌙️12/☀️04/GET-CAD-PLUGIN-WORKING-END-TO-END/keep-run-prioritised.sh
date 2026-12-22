#!/usr/bin/env bash
# 🚦️ Marks every waiting capacity request of one run (its pid and descendants) as top priority until that run ends.
# Usage: keep-run-prioritised.sh <pid>
set -u
export SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}"
root="$1"; seen=" "
family() { local p; echo "$1"; for p in $(pgrep -P "$1"); do family "$p"; done; }
while kill -0 "$root" 2>/dev/null; do
  pids=" $(family "$root" | tr '\n' ' ')"
  while read -r id pid; do
    case "$pids" in *" $pid "*) ;; *) continue ;; esac
    case "$seen" in *" $id "*) continue ;; esac
    repo scheduler prioritize "$id" >/dev/null 2>&1 && seen="$seen$id " && echo "$(date +%T) top: $id (pid $pid)"
  done < <(repo capacity status 2>/dev/null | sed -nE 's/.*(waiting|growing) ([A-Za-z0-9_-]+) .*pid ([0-9]+).*/\2 \3/p')
  sleep 30
done
