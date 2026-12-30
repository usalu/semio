#!/bin/sh
# 🧪️ Runs the job and actor packages live in one booked slot, then the six open laws again from the same binaries with the built-in runtime diagnostics.
# Rule for every run: never narrow the -p list, only the test filter.
# Output: 🗑️generated/rustB-patched-shared-job.txt (all laws) and 🗑️generated/rustB-job-trace.txt (96 B receiving law, four actor decoder laws, construction resume)
set -u
TICKET=$(cd "$(dirname "$0")" && pwd)
REPO=$(cd "$TICKET/../../../../../../.." && pwd)
OUT="$TICKET/🗑️generated"
packages=""
for p in job job-context job-context-step job-context-ledger job-receiving job-return-budget actor-retained-context; do packages="$packages -p semio-framework-$p"; done
cd "$REPO/🧰️framework" || exit 1
run() {
  SEMIO_OFFLOAD=never repo capacity run --memory=1700 --cpu=4 -- repo cargo --store=shared --configuration=prototype --parallelism=4 --language=en -- test $packages --features semio-framework-value/testkit --no-fail-fast "$@"
}
run > "$OUT/rustB-patched-shared-job.txt" 2>&1
echo "shared-job exit $?" >> "$OUT/rustB-patched-batches.txt"
SEMIO_RUNTIME_DIAGNOSTICS=1 RUST_BACKTRACE=1 run -- --nocapture --test-threads=1 \
  original_context_retirement_after_cancel_keeps_ledger_deadline_fuel_and_exact_heap \
  original_decoder_tests \
  deadline_interrupted_construction_resumes_the_original_candidate > "$OUT/rustB-job-trace.txt" 2>&1
echo "job-trace exit $?" >> "$OUT/rustB-patched-batches.txt"
