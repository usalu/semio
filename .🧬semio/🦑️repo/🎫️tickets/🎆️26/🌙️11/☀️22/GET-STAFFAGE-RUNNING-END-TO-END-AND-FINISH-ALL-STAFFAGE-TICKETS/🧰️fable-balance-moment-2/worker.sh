#!/bin/zsh
# 🧰️ One capacity grant of 1000 MB (top priority while it waits) that runs queued jobs one after the other: worker.sh [idle seconds]. A job is a file jobs/<name>.sh under ../🗑️generated/fable-balance-moment-2 (written as .tmp, renamed to .sh); its output goes to jobs/<name>.out and jobs/<name>.done appears when it ends. Stops when idle or when jobs/stop exists.
L="${0:A:h}"
R=/Users/ueli/Documents/semio
J="$L/../🗑️generated/fable-balance-moment-2/jobs"
mkdir -p "$J"; rm -f "$J/stop" "$J/granted"
cd "$R" || exit 1
repo capacity run --memory=1000 --language=en -- zsh -c '
J="$1"; idle=0; touch "$J/granted"
while [ $idle -lt $2 ] && [ ! -e "$J/stop" ]; do
  job=$(ls "$J"/*.sh 2>/dev/null | head -1)
  if [ -n "$job" ]; then idle=0; zsh "$job" > "${job%.sh}.out" 2>&1; mv "$job" "${job%.sh}.ran"; touch "${job%.sh}.done"; else idle=$((idle+1)); sleep 1; fi
done; rm -f "$J/granted"' _ "$J" "${1:-1800}" &
pid=$!
sleep 4
key=$(repo scheduler status --language=en --json 2>/dev/null | python3 -c "
import sys, json
t = sys.stdin.read()
q = json.loads(t[t.find('{'):])['queued']
print(min(q, key=lambda e: e['waitedMs'])['key'] if q else '')")
[[ -n "$key" ]] && repo scheduler prioritize "$key" --language=en > /dev/null 2>&1
for try in 1 2 3 4 5 6; do
  sleep 20; [[ -e "$J/granted" ]] && break
  gate=$(repo capacity status --language=en 2>/dev/null | grep "waiting [^ ]* command: wants 1 job(s), 1000 MB" | sort -t, -k3 | tail -1 | sed 's/.*waiting \([^ ]*\) .*/\1/')
  [[ -n "$gate" ]] && repo scheduler prioritize "$gate" --language=en > /dev/null 2>&1
done
wait $pid
