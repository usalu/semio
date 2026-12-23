#!/usr/bin/env bash
# Usage: watch-playground.sh <playground folder> <url>
# While the playground of <folder> builds, moves every waiting capacity request of a process working below <folder> to
# the front. Ends when the page answers, the playground process is gone, a new fault file appears or the disk runs low.
folder=$1; url=$2
cd "$(dirname "$0")/../../../../../../.." || exit 2
faults="$folder/.cache/f/faults"
before=$(ls "$faults" 2>/dev/null)
player=$(pgrep -f 'bun ./📜️script.ts dev playground raster react prototype' | head -1)
echo "playground pid $player"
done_ids=""
while true; do
  if [ -z "$player" ] || ! kill -0 "$player" 2>/dev/null; then echo "process ended"; break; fi
  if [ "$(ls "$faults" 2>/dev/null)" != "$before" ]; then echo "new fault file: $(ls -t "$faults" | head -1)"; break; fi
  if curl -s -o /dev/null --max-time 5 "$url"; then echo "serving"; break; fi
  free=$(df -g /private/tmp | awk 'END{print $4}')
  if [ "$free" -lt 9 ]; then echo "disk low: ${free} GB"; break; fi
  while read -r id pid; do
    [[ "$done_ids" == *" $id "* ]] && continue
    case "$(lsof -a -p "$pid" -d cwd -Fn 2>/dev/null | grep '^n' | cut -c2-)" in
      "$folder"*) repo scheduler prioritize "$id" >/dev/null 2>&1 && done_ids="$done_ids $id " && echo "prioritized $id (pid $pid) $(date +%H:%M:%S)" ;;
    esac
  done < <(repo capacity status 2>/dev/null | sed -nE 's/^\[capacity\] +waiting ([^ ]+) .*pid ([0-9]+).*/\1 \2/p')
  sleep 10
done
date +%H:%M:%S
ls -t "$faults" | head -2
