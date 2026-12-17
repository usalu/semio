#!/bin/zsh
# 🧪️ Flight 88 green run: waits for go88, then runs the Rust crates, every bun suite of the entry, mesh, heal and tiers folders, host-capacity under repo test-file (NUL list), typecheck declarations, entry law. Results in g88.status.
cd /Users/ueli/Documents/semio || exit 2
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/fly83"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS"
export SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off
S="$G/g88.status"
until [ -f "$G/go88" ]; do sleep 15; done
M="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
run() { name=$1; shift; repo cargo --store=shared --configuration=prototype -- "$@" > "$G/g88-$name.txt" 2>&1; rc=$?; echo "$(date +%H:%M) $name rc=$rc $(/usr/bin/grep -aE '^test result' $G/g88-$name.txt | head -3 | tr '\n' ' ') $(/usr/bin/grep -aE '^test .* FAILED' $G/g88-$name.txt | head -6 | tr '\n' ' ')" >> "$S"; }
bun_files() { tag=$1; shift; repo test-file "$@" > "$G/g88-bun-$tag.txt" 2>&1; rc=$?; echo "$(date +%H:%M) bun $tag rc=$rc $(/usr/bin/grep -aE '^ *[0-9]+ (pass|fail)$' $G/g88-bun-$tag.txt | tr '\n' ' ') $(/usr/bin/grep -aE '^test-file: ' $G/g88-bun-$tag.txt | tail -1)" >> "$S"; }
run engine-pkgs test -p semio-framework-replica-journal -p semio-framework-replica-engine-sets -p semio-framework-replica-engine-follow -p semio-framework-replica-state -p semio-framework-replica-book
run engine test -p semio-framework-replica-engine --test scenarios
run daemon test -p semio-framework-replica-daemon --tests
run attest test -p semio-framework-attest
run sidecars test -p semio-framework-replica-sidecars
run js-runtime test -p semio-framework-process-js-runtime
run capacity test -p semio-framework-capacity-decision -p semio-framework-capacity-run-admission -p semio-framework-capacity-run-request -p semio-framework-capacity-ledger -p semio-framework-repo-capacity-command -p semio-framework-repo-cargo-request
run compaction-supervisor test -p semio-framework-compaction -p semio-framework-replica-supervisor
run owned-child test -p semio-framework-process-owned-child
run grow test -p semio-framework-native-image-grow
run prelaunch test -p semio-framework-repo-prelaunch
run cli-full test -p semio-framework-repo-cli --lib
run doctor check -p semio-framework-repo-doctor --tests
find "$M/🔁️replica/🥾️entry/🧪️tests" \( -name "*.ts" -o -name "🟦️.ts" \) -not -path "*/🧫️fixtures/*" -not -name "🧰️support.ts" -print0 > "$G/g88-entry.list"
xargs -0 repo test-file < "$G/g88-entry.list" > "$G/g88-bun-entry.txt" 2>&1; echo "$(date +%H:%M) bun entry (all files, one call) rc=$? $(/usr/bin/grep -aE '^test-file: ' $G/g88-bun-entry.txt | tail -1)" >> "$S"
bun_files heal "$M/🔁️replica/🧪️tests/🩹️heal.ts"
find "$M/🔁️replica/🧷️sidecars/🕸️mesh" -path "*🧪️tests*" -name "*.ts" -not -path "*/🧫️fixtures/*" -print0 > "$G/g88-mesh.list"
xargs -0 repo test-file < "$G/g88-mesh.list" > "$G/g88-bun-mesh.txt" 2>&1; echo "$(date +%H:%M) bun mesh rc=$? $(/usr/bin/grep -aE '^test-file: ' $G/g88-bun-mesh.txt | tail -1)" >> "$S"
find "$M/🗜️compaction/🧪️tests" "$M/🗺️topology" "$M/🔁️replica/🧪️tests" -path "*tests*" -name "*.ts" -not -path "*/🧫️fixtures/*" -not -name "💥️killpoints.ts" -print0 > "$G/g88-wrv.list"
xargs -0 repo test-file < "$G/g88-wrv.list" > "$G/g88-bun-wrv.txt" 2>&1; echo "$(date +%H:%M) bun wrv paths (compaction TS, topology, replica tests incl. heal, book-compaction; killpoints excluded: pending until load drops) rc=$? $(/usr/bin/grep -aE '^test-file: ' $G/g88-bun-wrv.txt | tail -1)" >> "$S"
bun_files tiers "$M/🎣️tiers/🧪️tests/🟦️.ts"
bun_files consent-blocked "$M/🔁️replica/🥾️entry/🧪️tests/🟦️.ts"
P="🧰️framework/🔨️modules/🏃️process"
PB="$P/🏗️build"
find "$P/🪜️priority" "$B/🌐️remote-execution/🛰️sidecar/🧪️tests/🪜️priority" "$PB/📜️run-record/🧪️tests" "$B/🧹️cache-gc/🛌️idle" "$B/🌐️remote-execution/🚀️offload/🧪️tests/🚪️gate" "$B/🌐️remote-execution/🚀️offload/🧪️tests/🌐️cluster" \( -path "*tests*" -o -path "*🔒️single*" \) \( -name "*.ts" -o -name "*.test.ts" \) -not -path "*/🧫️fixtures/*" -print0 > "$G/g88-lanes.list"
xargs -0 repo test-file < "$G/g88-lanes.list" > "$G/g88-bun-lanes.txt" 2>&1; echo "$(date +%H:%M) bun lanes (priority CLN, sidecar priority, run-record RCU, cache-gc idle RCU, offload gate+cluster RCU; cluster token-wait red is known, not RCU's) rc=$? $(/usr/bin/grep -aE '^test-file: ' $G/g88-bun-lanes.txt | tail -1)" >> "$S"
find "$PB" -path "*owned-execution*" -path "*tests*" -name "*.ts" -print0 > "$G/g88-owned.list"
xargs -0 repo test-file < "$G/g88-owned.list" > "$G/g88-bun-owned.txt" 2>&1; echo "$(date +%H:%M) bun owned-execution (CLN cln-reds, needs a quiet window) rc=$? $(/usr/bin/grep -aE '^test-file: ' $G/g88-bun-owned.txt | tail -1)" >> "$S"
bun_files admission-real-cargo "$B/🌡️host-capacity/🛂️admission/🧪️tests/🟦️.ts"
find "$B/🌡️host-capacity" -path "*tests*" \( -name "*.test.ts" -o -name "🟦️.ts" -o -name "🥒️.feature" \) -print0 > "$G/g88-hostcap.list"
xargs -0 repo test-file < "$G/g88-hostcap.list" > "$G/g88-bun-hostcap.txt" 2>&1; echo "$(date +%H:%M) bun host-capacity rc=$? $(/usr/bin/grep -aE '^test-file: ' $G/g88-bun-hostcap.txt | tail -1) (compare to the HEAD-red list in result-fly83.md)" >> "$S"
repo typecheck --declarations --local "$M/🔁️replica/🥾️entry" "$M/🔁️replica/🧷️sidecars/🕸️mesh" > "$G/g88-decl.txt" 2>&1; echo "$(date +%H:%M) typecheck-declarations rc=$? $(tail -2 $G/g88-decl.txt | head -1 | cut -c1-160)" >> "$S"
/Users/ueli/.local/bin/bun "$T/fly85-entry-law.ts" > "$G/g88-entry-law.txt" 2>&1; echo "$(date +%H:%M) entry-law rc=$? $(tail -1 $G/g88-entry-law.txt | cut -c1-120)" >> "$S"
echo DONE >> "$S"
