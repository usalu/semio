#!/bin/zsh
# usage (cwd = checkout): tc-local.sh <out-prefix> <stage-dir>...  fallback when no worker answers: the same cumulative typecheck window run as ONE process on this machine (budget-table mutex, restored byte-identical)
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"; out=$1; shift
for i in $(seq 1 60); do mkdir "$P/budget-table" 2>/dev/null && { printf 'H232\n%s\n' $(date +%s) > "$P/budget-table/owner"; break; }; sleep 30; done
[ "$(head -1 $P/budget-table/owner)" = H232 ] || { echo nomutex > "$out.status"; exit 1; }
file=$(python3 "$T/🧰️scripts/H172/make-cum-typecheck.py" "$T/🧰️scripts/H172/proof" "$@") || { rm -r "$P/budget-table"; exit 1; }
B="🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🔣️.json"
cp "$B" "$out.budget-original"
python3 "$T/🧰️scripts/H172/budget-window.py" add "$file"
sleep 45
SEMIO_TEST_FILE_OFFLOAD=never repo test-file --lang=en "$file" > "$out.txt" 2>&1; echo $? > "$out.rc"
python3 "$T/🧰️scripts/H172/budget-window.py" remove "$file"
cmp "$out.budget-original" "$B" && echo budget-restored-identical > "$out.budget-check" || echo BUDGET-DIFFERS > "$out.budget-check"
rm -r "$P/budget-table"; echo done > "$out.status"
