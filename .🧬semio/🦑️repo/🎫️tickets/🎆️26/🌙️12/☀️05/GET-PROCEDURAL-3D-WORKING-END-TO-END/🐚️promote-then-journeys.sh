#!/usr/bin/env bash
# 🧭️ Promotes the sealed snapshot until it lands (up to 60 tries), restarts the resident graph service on it, then runs the generation3d journeys gate; usage: <log> <cases>.
log="$1"; cases="${2:-mount}"; T="$(cd "$(dirname "$0")" && pwd)"
cd /Users/ueli/Documents/semio || exit 2
for i in $(seq 1 60); do
  out=$(SEMIO_REPO_SEAL=promote repo scheduler status 2>&1); echo "$out" > "$log.promote.$i.log"
  echo "$out" | grep -qE '\(promoted\)|Promoted the sealed|^Scheduler:' && ! echo "$out" | grep -qE 'not promoted|SyntaxError|ReferenceError|already been declared' && break
  sleep 60
done
repo service host stop > "$log.service.log" 2>&1; repo service host start >> "$log.service.log" 2>&1
"$T/🐚️journeys-until-settled.sh" "$log" "$cases"
