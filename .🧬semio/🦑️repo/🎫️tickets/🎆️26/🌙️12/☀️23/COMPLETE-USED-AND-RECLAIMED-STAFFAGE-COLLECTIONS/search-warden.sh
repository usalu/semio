#!/bin/bash
# 🛑️ Ends searches of this session's own agents that run longer than a minute (whole-repo or whole-disk find and grep): search-warden.sh <session pid>
descends() { local p=$1; while [ -n "$p" ] && [ "$p" -gt 1 ]; do [ "$p" = "$2" ] && return 0; p=$(ps -o ppid= -p "$p" | tr -d ' '); done; return 1; }
while kill -0 "$1" 2>/dev/null; do
  ps axo pid=,etime=,time=,ucomm= | awk '($4=="bfs"||$4=="ugrep"||$4=="rg"||$4=="claude"){split($3,t,":"); if (t[1]*60+t[2]>40) print $1}' | while read -r pid; do
    [ "$pid" = "$1" ] && continue; args="$(ps -o args= -p "$pid" | cut -c1-200)"
    case "$args" in bfs*|ugrep*|rg*) descends "$pid" "$1" && kill "$pid" && echo "$(date +%H:%M:%S) $pid $args";; esac
  done; sleep 15; done
