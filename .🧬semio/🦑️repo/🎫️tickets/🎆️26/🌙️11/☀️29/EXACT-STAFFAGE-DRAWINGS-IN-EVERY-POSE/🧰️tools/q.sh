#!/bin/zsh
# 🚦️ Runs one script (of this folder, or an absolute path) through the machine-wide memory queue and records its peak: q.sh <megabytes> <timeout seconds> <name> <script> <args…> writes `$GEN/log/q-<name>.log` and appends exit code and largest resident set to `$GEN/log/runs.txt`.
source "${0:A:h}/env.sh"
mb="$1"; t="$2"; n="$3"; shift 3; mkdir -p "$GEN/log"; s="$1"; [[ "$s" == /* ]] || s="$X/$s"
cd "$R" && repo capacity run --memory="$mb" -- /usr/bin/time -l -o "$GEN/log/rss-$n.txt" timeout "$t" zsh "$s" "${@:2}" > "$GEN/log/q-$n.log" 2>&1
echo "$(date +%H:%M:%S) $n exit $? $(( $(awk '/maximum resident set size/{print $1}' "$GEN/log/rss-$n.txt") / 1048576 )) MB largest process ($mb MB reserved)" >> "$GEN/log/runs.txt"
