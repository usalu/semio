#!/bin/sh
# 🎯️ Runs one planned task inside the frozen copy, first in the capacity queue, and ends with a short report: copy-task.sh <log-name> <project:target> [arguments]...
here=$(cd "$(dirname "$0")" && pwd -P); L="$here/🗑️generated/components/$1.log"; shift
sh "$here/copy-run.sh" run "$@" --language=en > "$L" 2>&1 & P=$!
sh "$here/copy-first.sh" $P >/dev/null 2>&1 &
wait $P; code=$?; echo "EXIT $code $(date '+%H:%M:%S')" >> "$L"
date; echo "code $code, $(grep -aEc '^ *Compiling ' "$L") crates"
grep -aE '^error' "$L" | sort | uniq -c | cut -c1-300 | tail -12
grep -avE "still (working|running)|^\[script\]|graph service|^warning|^ *\||^ *=|^ *-->|^[0-9 ]+\||Reading the project" "$L" | tail -9 | cut -c1-420
