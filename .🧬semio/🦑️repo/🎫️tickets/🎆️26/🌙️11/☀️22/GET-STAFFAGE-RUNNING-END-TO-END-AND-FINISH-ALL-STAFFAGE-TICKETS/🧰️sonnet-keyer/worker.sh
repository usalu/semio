#!/bin/zsh
# 🧰️ One capacity grant of 1200 MB that runs queued commands one after the other: worker.sh [idle seconds]. A job is a file jobs/<name>.sh (write it as .tmp, rename it to .sh); its output goes to jobs/<name>.out and jobs/<name>.done appears when it ends. Stops when idle or when jobs/stop exists.
L="${0:A:h}"
R=/Users/ueli/Documents/semio
mkdir -p "$L/../🗑️generated/sonnet-keyer/jobs"
cd "$R" || exit 1
repo capacity run --memory=1000 --language=en -- zsh -c '
J="$1/../🗑️generated/sonnet-keyer/jobs"; idle=0
while [ $idle -lt ${2:-3600} ] && [ ! -e "$J/stop" ]; do
  job=$(ls "$J"/*.sh 2>/dev/null | head -1)
  if [ -n "$job" ]; then idle=0; zsh "$job" > "${job%.sh}.out" 2>&1; mv "$job" "${job%.sh}.ran"; touch "${job%.sh}.done"; else idle=$((idle+1)); sleep 1; fi
done' _ "$L" "${1:-3600}"
