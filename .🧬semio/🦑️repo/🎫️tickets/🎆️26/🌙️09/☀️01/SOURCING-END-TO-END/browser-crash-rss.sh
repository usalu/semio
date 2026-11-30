#!/bin/sh
# 📈️ Samples the resident set of the journey runner and its chrome-headless-shell tree every 5 s into `🗑️generated/browser-crash-rss.log` until the file named by `$1` appears.
# @see ./journey-kit.ts
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
log="$here/🗑️generated/browser-crash-rss.log"; : > "$log"
while [ ! -e "$1" ]; do
  ps -axo pid=,rss=,command= | awk -v t="$(date +%T)" '/chrome-headless-shell|sourcing-journey/ && !/awk|rss.sh/ {n++; s+=$2; if (/Renderer|renderer/) r+=$2; if (/sourcing-journey/) b+=$2} END {printf "%s procs=%d total_mb=%d renderer_mb=%d bun_mb=%d\n", t, n, s/1024, r/1024, b/1024}' >> "$log"
  sleep 5
done
