#!/usr/bin/env bash
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END"; G="$T/🗑️generated"; mkdir -p "$G"
export SEMIO_FLEET_GRAPH=off
step(){ name=$1; shift; for try in 1 2 3; do mkdir -p "$G"; echo "=== $name try$try $(date)"; timeout 7200 "$@" 2>&1 | tee "$T/$name-try$try.log" > "$G/comp-$name.txt"; rc=${PIPESTATUS[0]}; echo "$name exit=$rc $(date)"; [ $rc -eq 0 ] && { rm -f "$T/$name-try$try.log"; return 0; }; grep -v "still working" "$T/$name-try$try.log" | grep -E "^error|exceeds|failed to load|refus" | head -6 | cut -c1-300; repo service host stop >/dev/null 2>&1; sleep 30; done; return 1; }
[ "$1" = "skip-install" ] || step install repo run repo-mcp:install || exit 1
ls -la ~/.local/bin/repo
for t in ${MODELS:-note stdio-text gis stdio}; do step $t repo run semio-hub-$t-component:component:prototype; done
mkdir -p "$G"; cd "$T" && PROBE_STDERR=🗑️generated/e2e-stderr.txt timeout 3600 python3 🐍️probe-flow.py 🧪️flow-e2e.jsonl 600 > 🗑️generated/e2e-out.jsonl 2>&1; echo "e2e exit=$? $(date)"; tail -30 🗑️generated/e2e-out.jsonl | cut -c1-300
