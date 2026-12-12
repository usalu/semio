#!/bin/sh
cd "$(dirname "$0")/../../../../../../.." || exit 1
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated"
D="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
i=0
while [ $i -lt 150 ]; do
 (cd "$D" && "$BUN" -e 'await import("../🏛️sealed/🟦️.ts");await import("../🏛️sealed/🚦️trampoline/🟦️.ts")' >/dev/null 2>&1) && break
 i=$((i+1)); sleep 10
done
[ $i -ge 150 ] && { echo "door never loaded" > "$G/merge-verify.txt"; exit 1; }
: > "$G/merge-verify.txt"
for f in "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/♻️reclaim/🧪️tests/🟦️.ts" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧊️frozen/📋️used/🧪️tests/🟦️.ts"; do
 echo "### $f" >> "$G/merge-verify.txt"; timeout 1500 repo --language=en test-file -- "$f" 2>&1 | tail -8 >> "$G/merge-verify.txt"
done
for t in "semio_framework_capacity_decision::persistent_holder::the_rust_evaluator_counts_persistent_holders_out_of_the_reachable_memory_exactly_like_the_python_oracle" "semio_framework_capacity_decision::light_lane::the_rust_evaluator_runs_the_light_lane_like_the_oracle_and_the_shared_vectors" "semio_framework_capacity_decision::allowance::the_rust_evaluator_runs_the_allowed_requests_ahead_exactly_like_the_python_oracle" "semio_framework_capacity_run_admission::tests::small_fixed_requests_the_light_lane_admits_are_never_left_waiting_for_the_exact_reservation" "semio_framework_capacity_run_admission::tests::stable_contract_refuses_only_readable_matching_observations"; do
 echo "### $t" >> "$G/merge-verify.txt"; timeout 2400 repo --language=en test-rust "$t" 2>&1 | tail -15 >> "$G/merge-verify.txt"
done
echo DONE >> "$G/merge-verify.txt"
