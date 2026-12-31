#!/bin/sh
# usage: after-the-hold.sh ; only once the main session has lifted the hold of 30 December, 14:42. Starts again what was paused: relief (with follow-up), the missing-half watcher, m03's listing. The queue step (first-tests.sh) is started by hand as a background task.
C="$(cd "$(dirname "$0")" && pwd)" || exit 9
pgrep -f "relief.py 19" >/dev/null || nohup python3 -B -I "$C/relief.py" 19 >> "$C/🗑️generated/relief.log" 2>&1 &
pkill -CONT -f "half-watch-2.py 59000"
pgrep -f "full-listing.py m03" >/dev/null || nohup sh "$C/list-until-done.sh" m03 9 >> "$C/🗑️generated/list-m03.log" 2>&1 &
sleep 2; pgrep -fl "relief.py|half-watch-2|list-until" | cut -c1-120
