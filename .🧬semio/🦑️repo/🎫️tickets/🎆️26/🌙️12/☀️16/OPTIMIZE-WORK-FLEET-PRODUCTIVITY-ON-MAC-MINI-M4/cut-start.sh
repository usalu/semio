#!/bin/bash
# ✂️ Starts one cut: pauses the given writer, proves the daemon state, batch, lock and tiers schema are the tested ones, sets aside the sealed pointers, starts the install with the build-root gate and switches the writer back on after the build snapshot (20 minutes at the latest).
cd /Users/ueli/Documents/semio || exit 1
S=/private/tmp/claude-501/s/987926394926/scratchpad; T=$(ls -d .🧬semio/🦑*/🎫*/🎆*26/🌙*12/☀*16/OPTIMIZE-WORK-FLEET*); W=$1; N=$2; L="$T/🗑️generated/install$N.log"
B=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
M=🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon
echo "$(date +%T) $W off: $(CAP=2000 $S/mc.sh $W sync-off 2>&1 | tr -d '\000-\037' | grep -oE '"was":"[a-z]+"')"; off=$(date +%s)
back() { echo "$(date +%T) $W on: $(CAP=2000 $S/mc.sh $W sync-on 2>&1 | tr -d '\000-\037' | grep -oE '"was":"[a-z]+"')"; }
find "$M" -type f \( -name '*.rs' -o -name '*.json' -o -name '*.toml' \) -not -path '*/target/*' -exec shasum -a 256 {} + | sort -k2 | diff -q - "$T/🗑️generated/daemon-state-tested.txt" >/dev/null || { echo "daemon state differs from the tested one"; back; exit 1; }
[ -z "$(python3 "$T/land-batch.py" | head -1)" ] || { echo "batch differs"; back; exit 1; }
[ "$(shasum -a 256 Cargo.lock | cut -c1-12)" = 81d7cea136ff ] && [ "$(shasum -a 256 "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🧬️schema/🔣️.json" | cut -c1-12)" = b2404d3fc100 ] || { echo "lock or tiers schema differs"; back; exit 1; }
echo "$(date +%T) tested state proven; pointers set aside: $(timeout 60 $B $S/setaside.ts $(date +%H%M) | wc -l)"
: > "$L"; SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off SEMIO_SOURCE_SNAPSHOT_MODE=on timeout -s KILL 7000 repo run repo-mcp:install --language=en > "$L" 2>&1 & ip=$!; echo $ip > $S/install$N.pid; echo "$(date +%T) install started pid $ip"
python3 "$T/build-root-gate.py" "$L" $S/meta.json $S/install$N.pid > "$T/🗑️generated/gate$N.log" 2>&1 & gp=$!
while ! grep -q "Snapshot [0-9a-f]* captured" "$L" && kill -0 $ip 2>/dev/null && [ $(( $(date +%s) - off )) -lt 1190 ]; do sleep 5; done
grep -o "Snapshot [0-9a-f]* captured[^;]*" "$L" | head -1; back
wait $ip; rc=$?; kill $gp 2>/dev/null; echo "$(date +%T) install rc=$rc"; tail -3 "$T/🗑️generated/gate$N.log"; grep -E "\[green\]|is published for the fleet|Installed native" "$L" | cut -c1-200
