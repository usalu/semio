#!/bin/bash
# 🧾️ One round from one fresh copy: bash round.sh <name> <digest file>. Hub crates in <name>-hub.txt, root crates in <name>-root.txt.
T="$1"; N="$2"; G="$T/🗑️generated/fleet"; B=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); export WORKERS="g1-m02 g1-m16 g1-m18 g1-m07"
rm -f "$G/crates-$N-guest.log" "$G/$N.digest"
until head -1 "$T/report-live-tree.md" | grep -q 'live-next: free' && $B "$T/fleet-lock-gaps.ts" 🌎️hub >/dev/null && $B "$T/fleet-lock-gaps.ts" . >/dev/null; do sleep 5; done
bash "$T/fleet-crates.sh" $N-guest . native "$(paste -sd, - < "$G/$N-root.txt")" & first=$!
until S=$(grep -m1 -aoE 'source: sent.*--source=[0-9a-f]{64}' "$G/crates-$N-guest.log" 2>/dev/null | grep -oE '[0-9a-f]{64}$') && [ -n "$S" ]; do kill -0 $first 2>/dev/null || exit 1; sleep 3; done; echo "$S" > "$G/$N.digest"; echo "copy $S $(date +%T)"
bash "$T/fleet-crates.sh" $N-hub 🌎️hub wasm32-wasip2 "$(paste -sd, - < "$G/$N-hub.txt")" $S & hub=$!
wait $first; TESTS=1 bash "$T/fleet-crates.sh" $N-tests . native semio-os-mcp-plugin-runtime,semio-os-store-sync-tests-2 $S
wait $hub; bash "$T/fleet-crates.sh" $N-d ✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural wasm32-wasip2 semio-s-plugin-playbook-procedural-component $S
bash "$T/fleet-crates.sh" $N-server 🌎️hub native semio-hub,semio-hub-pair-blob-routes,semio-hub-session-routes $S
