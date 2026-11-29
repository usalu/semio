#!/bin/zsh
# usage (cwd = checkout): tc-local.sh <out-prefix> <stage-dir>...: like tc.sh, but the typecheck test runs on this machine (one process), for when no worker has headroom; holds the budget-table mutex only for the window
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"
out=$1; shift
for i in $(seq 1 60); do mkdir "$P/budget-table" 2>/dev/null && { printf 'H227\n%s\n' $(date +%s) > "$P/budget-table/owner"; break; }; sleep 60; done
[ "$(head -1 $P/budget-table/owner 2>/dev/null)" = H227 ] || { echo nomutex > "$out.status"; exit 1; }
file=$(python3 "$T/🧰️scripts/H172/make-cum-typecheck.py" "$T/🧰️scripts/H172/proof" "$@") || { rm -r "$P/budget-table"; exit 1; }
print -r -- "$file" > "$out.files"
B="🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🔣️.json"
cp "$B" "$out.budget-original"
python3 "$T/🧰️scripts/H172/budget-window.py" add "$file" || { rm -r "$P/budget-table"; exit 1; }
sleep 5
SEMIO_LANGUAGE=en SEMIO_TEST_FILE_OFFLOAD=never repo test-file "$file" > "$out.run" 2>&1
python3 "$T/🧰️scripts/H172/budget-window.py" remove "$file"
cmp "$out.budget-original" "$B" && echo budget-restored-identical > "$out.budget-check" || echo BUDGET-DIFFERS > "$out.budget-check"
rm -r "$P/budget-table"; echo done > "$out.status"
