#!/bin/zsh
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"; SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H312
G="$T/wave-1127/🗑️generated/H312"; rm -f "$G/tc.done"
n=
for t in $(seq 1 60); do for k in 1 2 3 4 5 6; do if mkdir "$P/slot-$k" 2>/dev/null; then n=$k; break; fi; o=$(sed -n 2p "$P/slot-$k/owner" 2>/dev/null); if [ -n "$o" ] && [ $(( $(date +%s) - o )) -gt 1800 ]; then rm -r "$P/slot-$k"; fi; done; [ -n "$n" ] && break; sleep 30; done
[ -n "$n" ] || { echo noslot > "$G/tc.done"; exit 1; }
printf 'H312\n%s\n' $(date +%s) > "$P/slot-$n/owner"
for d in f3; do
for i in 1 2 3 4 5 6; do
BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H219/gate-typecheck.ts" $SP/$d > "$G/$d.out" 2>&1
grep -q '"kind": "unavailable"' "$G/$d.out" || break; sleep 40; done
done
rm -r "$P/slot-$n"; echo done > "$G/tc.done"
