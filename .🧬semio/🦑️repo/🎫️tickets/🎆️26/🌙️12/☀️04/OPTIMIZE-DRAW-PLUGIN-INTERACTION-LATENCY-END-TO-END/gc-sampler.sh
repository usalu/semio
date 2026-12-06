#!/bin/sh
# samples the process table each second while the gc runs, so the sender of a SIGTERM can be matched by time
OUT="$1"; : > "$OUT"
while :; do date '+## %H:%M:%S' >> "$OUT"; ps -axo pid,ppid,lstart,command | grep -E "repo|bun|disk|warden" | grep -v grep | cut -c1-200 >> "$OUT"; sleep 2; done
