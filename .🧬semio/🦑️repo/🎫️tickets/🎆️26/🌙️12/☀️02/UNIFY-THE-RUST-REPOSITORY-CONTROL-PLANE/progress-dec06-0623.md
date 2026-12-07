# Control plane progress · 6 December, 06:23 CET

## Verified changes

The Rust ticket purge now requires exact Unicode paths in its JSON plan and checks that each planned path belongs to its declared base directory. The previous conversion could give two different native names the same printable path. An unrepresentable tracked name now makes tracking unknown and preserves that ticket's generated output. A regression uses a real Git index containing a raw non-UTF-8 byte and a physical file named with the Unicode replacement character. The public apply operation preserved the file and returned the expected skip. All 24 ticket library tests passed. An independent Python check passed the shared path vectors and all 19 purge scenarios.

The matched worker benchmark on a 617,137-byte graph slice produced the same output digest across revisions. Across two observations per revision in reversed order, the median fell from 17.85 seconds to 6.94 seconds. This measures worker execution on one workload using the unoptimized Cargo development build. Release latency still needs a separate measurement. The ordinary CLI returned identical 20,097-byte documents in English and German in 15.42 and 15.61 seconds. Both used the resident path. The full fixture failed a separate requirement for evidence that the cold graph had inferred the owner's targets in Rust. The repeat now captures the cold host's profile immediately after the request and preserves diagnostics from that host. Both native inference assertions remain in force.

## Execution and timing

The previous resident-inputs agent hit its usage limit. A Terra agent took over inspection, and the coordinator owns the rerun. Two Sol agents are verifying the standalone dashboard and worker dispatch. The fleet advertised 15 ready workers, but an explicitly named worker could not be dispatched because the cache health endpoint was unreachable. The matching local doctor command exited 0. The host reported load 28.9 across 10 cores. Load includes waiting work and does not measure CPU utilization.

The next expected result is the cold-host diagnostic, within several minutes of local capacity admission if the fixture completes normally. The complete delivery date still depends on the dashboard interaction test, a successful fleet data path, native Windows execution, and remaining runtime migration. The earlier Linux ARM64 installed/corrupt verification and completed cleanup are recorded in the [04:42 report](progress-dec06-0442.md).

## Development speed

For this workload the largest measured code improvement came from validating a decoded value directly and eliminating a second parse. Preserve the single-pass decoder, a matched workload with a known output digest, and the public bilingual fixture so future optimizations can prove both latency and behavior. Capture proof from the specific host that performed the operation before running subsequent commands. Reuse the [resident verifier](run-resident-inputs-public.py) with an immutable binary and explicit input paths so a replacement agent can reproduce a failed run without reconstructing shell history.

At 06:23 CET the remote cache started answering probes again. A second dispatch reached the scheduler. It returned zero eligible workers for the 3,072 MiB action, so a successful remote execution is still open.

The Rust projection worker sets the authored-owner capability from its protocol schema when configuring child processes. The repeat relies on that production path.
