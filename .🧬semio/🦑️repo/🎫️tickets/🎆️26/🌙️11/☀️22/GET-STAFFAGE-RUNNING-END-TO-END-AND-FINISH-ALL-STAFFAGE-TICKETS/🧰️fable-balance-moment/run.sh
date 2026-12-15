#!/bin/zsh
# 🏃️ One capacity grant (MEMORY, 1000 MB by default, marked top priority while it waits) for a command of this lane: run.sh <output name> <script of this folder | absolute command> <args…> → ../🗑️generated/fable-balance-moment/<output name>.txt
L="${0:A:h}"
R=/Users/ueli/Documents/semio
cd "$R" || exit 1
out="$L/../🗑️generated/fable-balance-moment/$1.txt"; shift
script="$1"; shift
[[ "$script" == /* || "$script" == 🎓️* ]] || script="$L/$script"
mkdir -p "${out:h}"
repo capacity run --memory=${MEMORY:-1000} --language=en -- repo tools exec bun -- "$script" "$@" > "$out.raw" 2>&1 &
pid=$!
sleep 4
key=$(repo scheduler status --language=en --json 2>/dev/null | python3 -c "
import sys, json
t = sys.stdin.read()
q = json.loads(t[t.find('{'):])['queued']
print(min(q, key=lambda e: e['waitedMs'])['key'] if q else '')")
[[ -n "$key" ]] && repo scheduler prioritize "$key" --language=en > /dev/null 2>&1
wait $pid; code=$?
grep -v '^Run 2026\|^\[capacity\]\|^\[tools\]\|^Waiting\|^Queued' "$out.raw" > "$out"; rm -f "$out.raw"
echo "exit $code → $out ($(wc -l < "$out") lines)"
