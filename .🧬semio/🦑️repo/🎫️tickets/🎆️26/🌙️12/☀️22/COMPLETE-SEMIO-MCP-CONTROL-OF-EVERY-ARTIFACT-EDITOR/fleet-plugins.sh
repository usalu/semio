#!/bin/bash
# 🌊️ One round of live-next: bash fleet-plugins.sh <number> <file with the crates to check first, one per line>. One copy for the whole round, or the one named by DIGEST.
# Order: the named crates (24 per request, the command line of a worker is limited), GATEWAY=1 semio-os-mcp with the store replay, plugin groups A and B of fleet-groups.json on two workers when both answer, sourcing, playbook-procedural, HUB=1 the hub server crates. ONLY_A=1 leaves group B out. Results: crates-<number>-*.log and .cache/f/remote-operations/day/crates-<number>-*.
T="$(cd "$(dirname "$0")" && pwd)"; N="$1"; G="$T/🗑️generated/fleet"; export WORKERS="g1-m02 g1-m18 g1-m07"; W=wasm32-wasip2
group() { python3 -c "import json,sys;print(','.join(json.load(open(sys.argv[1]))[int(sys.argv[2])]))" "$T/fleet-groups.json" "$1"; }
check() { bash "$T/fleet-crates.sh" "$N-$1" "$2" "$3" "$4" $D; }
D="$DIGEST"; split -l 24 "$2" "$G/$N-part-"; i=0
for part in "$G/$N-part-"*; do
  i=$((i+1)); check "first$i" 🌎️hub $W "$(paste -sd, "$part")"; rm "$part"
  [ -n "$D" ] || D="$(grep -aoE 'source: sent.*--source=[0-9a-f]{64}' "$G/crates-$N-first1.log" | tail -1 | grep -oE '[0-9a-f]{64}$')"
  [ -n "$D" ] || { echo "no copy"; exit 1; }
done
echo "$D" > "$G/$N.digest"
[ -z "$GATEWAY" ] || check gateway . native semio-os-mcp,semio-os-store-initialization-replay
( WORKERS="g1-m18 g1-m02 g1-m07" check a 🌎️hub $W "$(group 0)" ) & a=$!
[ -n "$ONLY_A" ] || check b 🌎️hub $W "$(group 1)"; wait $a
check c 🌎️hub/🧩️compositions/🪵️sourcing $W semio-hub-sourcing-component
check d ✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural $W semio-s-plugin-playbook-procedural-component
[ -z "$HUB" ] || check hub 🌎️hub native semio-hub,semio-hub-directory,semio-hub-directory-sqlite,semio-hub-directory-postgres,semio-hub-directory-neo4j,semio-hub-pair-blob-routes,semio-hub-session-routes
echo "round $N done $(date +%T)"
