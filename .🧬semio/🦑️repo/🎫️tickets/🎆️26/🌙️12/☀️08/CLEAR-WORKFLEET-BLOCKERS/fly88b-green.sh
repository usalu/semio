#!/bin/zsh
# 🧪️ Flight 88 green run, part two (WRV, FWC): WRV's posted paths that fly88-green.sh does not cover (healer, supervisor adopt-store and directed, attest TS, killpoints). Starts after g88.status is DONE; results in g88b.status.
cd /Users/ueli/Documents/semio || exit 2
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/fly83"
export SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off
S="$G/g88b.status"
until /usr/bin/grep -q DONE "$G/g88.status" 2>/dev/null; do sleep 20; done
M="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"
one() { tag=$1; f=$2; repo test-file "$f" > "$G/g88b-$tag.txt" 2>&1; rc=$?; echo "$(date +%H:%M) $tag rc=$rc $(/usr/bin/grep -aE '^ *[0-9]+ (pass|fail)$' $G/g88b-$tag.txt | tr '\n' ' ')" >> "$S"; }
one attest-ts "$M/🩺️attest/🧪️tests/🟦️.ts"
one supervisor "$M/🔁️replica/🛟️supervisor/🧪️tests/🟦️.ts"
one supervisor-directed "$M/🔁️replica/🛟️supervisor/🧪️tests/🛰️directed.ts"
one book-compaction "$M/🔁️replica/🧪️tests/🗜️book-compaction.ts"
one healer "$M/🔁️replica/🧷️sidecars/🚑️healer/🧪️tests/🟦️.ts"
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
RE="$B/🏗️build/🌐️remote-execution"
one green-generation "$B/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🧪️tests/🟦️.ts"
one client-green "🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/🟢️green/🧪️tests/🟦️.ts"
one sidecar-ready "$RE/🛰️sidecar/🚦️ready/🧪️tests/🟦️.ts"
one process-tree "$RE/🛰️sidecar/🚦️ready/🌲️process-tree/🧪️tests/🟦️.ts"
one placement "$RE/🚀️offload/🛰️remote-operation/🎯️placement/🧪️tests/🟦️.ts"
one fleet-ranking "$RE/🚀️offload/🛰️remote-operation/🧪️tests/fleet-ranking.test.ts"
find "$RE/🚀️offload/🔬️checkout-test/🧭️replica" "$RE/🛰️sidecar/🚦️ready/🩺️workers/🧪️tests" -path "*tests*" -name "*.ts" -print0 > "$G/g88b-fwc2.list"
xargs -0 repo test-file < "$G/g88b-fwc2.list" > "$G/g88b-fwc2.txt" 2>&1; echo "$(date +%H:%M) fwc round 2 (eligibility, replica tests, workers tests) rc=$? $(/usr/bin/grep -aE '^test-file: ' $G/g88b-fwc2.txt | tail -1)" >> "$S"
LED="$B/⚡️caching/💾️storage/🧾️ledger"
find "$LED" -path "*🧪️tests*" -name "*.ts" -not -path "*/🧫️fixtures/*" -print0 > "$G/g88b-rcu.list"
printf '%s\0' "$B/⚡️caching/🦀️cargo/🗃️unit-cache/🧭️remap/🧪️tests/🔗️link-names/🟦️.ts" "$RE/🚀️offload/🧪️tests/🌐️cluster/🟦️.ts" "$RE/🚀️offload/🧪️tests/🔗️native-link/🌐️cluster/🟦️.ts" "$B/🏗️build/🏛️sealed/📊️status/🧪️tests/🟦️.ts" >> "$G/g88b-rcu.list"
xargs -0 repo test-file < "$G/g88b-rcu.list" > "$G/g88b-rcu.txt" 2>&1; echo "$(date +%H:%M) rcu round 2 (ledger within split, status, link-names, cluster x2) rc=$? $(/usr/bin/grep -aE '^test-file: ' $G/g88b-rcu.txt | tail -1)" >> "$S"
one gc-idle-admission "$B/🏗️build/🧹️cache-gc/🛌️idle/🧪️tests/🚪️admission/🟦️.ts"
one gc-idle-single "$B/🏗️build/🧹️cache-gc/🛌️idle/🔒️single/🧪️tests/🟦️.ts"
repo cargo --store=shared --configuration=prototype -- test -p semio-repo-cache-gc-idle > "$G/g88b-gc-idle-crate.txt" 2>&1; echo "$(date +%H:%M) cargo test semio-repo-cache-gc-idle rc=$? $(/usr/bin/grep -aE '^test result' $G/g88b-gc-idle-crate.txt | head -3 | tr '\n' ' ')" >> "$S"
repo cargo --store=shared --configuration=prototype -- check -p semio-repo-cache-gc-idle -p semio-framework-replica-daemon -p semio-framework-replica-sidecars -p semio-framework-replica-supervisor -p semio-framework-attest -p semio-framework-compaction -p semio-framework-process-owned-child -p semio-framework-capacity-decision -p semio-framework-repo-cargo-request -p semio-framework-repo-cli -p semio-framework-runtime-language -p semio-framework-replica-apply -p semio-framework-replica-converge -p semio-framework-replica-delete-breaker -p semio-framework-replica-engine -p semio-framework-replica-journal -p semio-framework-replica-undo -p semio-framework-repo-cargo-lanes -p semio-framework-repo-cli-launcher-context -p semio-framework-repo-cli-replica-verbs -p semio-framework-repo-land-status-command -p semio-framework-repo-library-build-unit-exec -p semio-framework-repo-run-record -p semio-framework-repo-rust-change-command --tests > "$G/g88b-check.txt" 2>&1; echo "$(date +%H:%M) cargo check (every crate of the green run plus the new one, after the Cargo.lock change; not --workspace) rc=$? $(/usr/bin/grep -aE '^error' $G/g88b-check.txt | head -3 | tr '\n' ' ')" >> "$S"
one killpoints "$M/🗜️compaction/🧪️tests/💥️killpoints.ts"
echo DONE >> "$S"
