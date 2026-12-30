#!/bin/bash
# ⏫️ Gives every waiting memory request (base grant and growth) of this Mac's release build, and only those, the top priority of the capacity gate. A request is ours when its pid descends from release.sh. Ends when release.sh ends. Usage: prioritize-ours.sh
ticket="$(cd "$(dirname "$0")" && pwd)"; cd "$ticket/../../../../../../.." || exit 1
ours() { local p="$1"; while [ -n "$p" ] && [ "$p" -gt 1 ]; do [ "$p" = "$2" ] && return 0; p="$(ps -o ppid= -p "$p" | tr -d ' ')"; done; return 1; }
done_ids=" "
while run="$(pgrep -f "${RUN_PATTERN:-second-build/release\.sh}" | head -1)"; [ -n "$run" ]; do
  while read -r id pid; do
    case "$done_ids" in *" $id "*) continue ;; esac
    ours "$pid" "$run" || continue
    done_ids="$done_ids$id "
    repo scheduler prioritize "$id" > /dev/null 2>&1 && echo "$(date +%T) top $id pid $pid"
  done < <(repo capacity status 2>/dev/null | sed -nE 's/^\[capacity\]   waiting ([^ ]+) [^:]+: .* pid ([0-9]+)$/\1 \2/p')
  sleep 10
done
