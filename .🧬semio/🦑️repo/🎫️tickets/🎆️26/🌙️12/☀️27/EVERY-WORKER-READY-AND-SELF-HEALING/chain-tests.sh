#!/bin/sh
# ⛓️ Runs every test that covers the changed parts of the gate chain, one file at a time, on the chain, and on live too where the chain is not green, in copies with real folders, under the write guard; waits while the load of the machine is above the limit. Usage: chain-tests.sh <scratch folder> <load limit> <stage>...
R=/Users/ueli/Documents/semio; cd "$R" || exit 2; X="$1"; LIM="$2"; shift 2
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27"; G="$T/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/no-write-to-live.sh"; M="$T/EVERY-WORKER-READY-AND-SELF-HEALING/mirror2.py"
P="🧰️framework/🔨️modules/🏃️process"; L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"; H="$P/🏗️build/🌡️host-capacity"; B="$L/🏗️build"
calm(){ while [ "$(sysctl -n vm.loadavg | awk '{print int($2)}')" -gt "$LIM" ]; do sleep 30; done; }
calm; mkdir -p "$X/chain" "$X/none"; [ -d "$X/c" ] || for s in "$@"; do cp -R "/Users/ueli/.local/share/semio/$s/tree/" "$X/chain/"; done
[ -d "$X/c" ] || sh "$G" python3 -I "$M" "$X/c" "$X/chain" "$P" "$L" || exit 3; [ -d "$X/l" ] || sh "$G" python3 -I "$M" "$X/l" "$X/none" "$P" "$L" || exit 3; echo "laid $(date +%T)"
export SEMIO_REPO_SELF_REINSTALL=off BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
{ printf '%s\n' "$H/🧪️tests/✂️cut-run/🟦️.ts" "$H/🧪️tests/💰️funded-plan/🟦️.ts" "$H/🧪️tests/💰️funded-plan/gate.test.ts" "$H/🧪️tests/🚏️grant-standing/🟦️.ts" "$H/🧪️tests/🧗️ladder/🚪️gate/🟦️.ts" "$H/🧪️tests/🪫️shrink-grant/🟦️.ts" "$B/🏡️resident/🧪️tests/🛎️service-capacity/lent.test.ts" "$B/🏡️resident/🧪️tests/🛎️service-capacity/🟦️.ts" "$B/🏡️resident/🧪️tests/🛎️service-capacity/overlap.test.ts" "$B/🌡️host-capacity/🧪️tests/🚪️root-command/🟦️.ts" "$P/🧭️routing/📥️invocation/🏃️process/🧪️tests/⏳️admission/service.ts" "$B/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/grants-mirror.test.ts" "$H/⏳️published-waiters/🧪️tests/🟦️.test.ts"
  for d in "$H/🧪️tests" "$H/🎫️gate/🧪️tests" "$H/📐️estimates" "$B/🌡️host-capacity/🧪️tests" "$B/🔬️test-file/🧪️tests" "$B/🔬️typecheck/🛂️capacity" "$B/🌐️remote-execution/🧪️tests/🎟️lease" "$P/🧰️tools/🧪️tests"; do grep -rlE "withHostCapacityV1|learnableHostRunV1|recordHostOutcomeV1|chargedHostMegabytesV1|planHostCapacityV1|createTestFileCapacityV1|withTypecheckCompilerCapacityV1|createRemoteExecutionLeaseV1|evaluateHostCapacityV1|🏃️run/🟦️.ts" "$d" --include='*.ts'; done | sort; } | awk '!s[$0]++' > "$X/files.txt"; echo "$(wc -l < "$X/files.txt") files"
while IFS= read -r f; do grep -qxF "$f" "$X/done.txt" 2>/dev/null && continue; n=$(printf '%s' "$f" | sed 's/.*modules\///;s/.*🏗️build\///')
 ok=; for v in c l; do [ "$v$ok" = lyes ] && continue; [ -f "$X/$v/$f" ] || { echo "$v | absent | $n"; continue; }; calm
  repo capacity run --memory=512 -- sh "$G" sh -c 'cd "$1" && shift && exec timeout 240 nice /Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun test "$@"' sh "$X/$v" "./$f" > "$X/one.log" 2>&1 < /dev/null; e=$?; [ "$v$e" = c0 ] && ok=yes
  echo "$v | exit $e | $(grep -E '^ *[0-9]+ (pass|fail)' "$X/one.log" | tr -s ' \n' ' ')| $n"; grep -E '^\(fail\)|^error:' "$X/one.log" | cut -c1-190 | head -5; done; printf "%s\n" "$f" >> "$X/done.txt"; done < "$X/files.txt"
echo "end $(date +%T)"
