# Pane broker memory admission after cache recovery

The authenticated cache first reported 456 accepted writes at 17:44:57 UTC, then 3,996 at 17:46:01 UTC. The latter sample had 19,744,359 bytes above the effective reserve. The cache and replica gates passed twice for g1-m15 and the Pane waiter submitted the actual 3,072 MB test-file request. The broker returned a terminal unavailable fault, exit 2, because the pinned worker lacked headroom. It produced no signed operation result and ran no test assertion.

The shared authenticated observation now exposes the scheduler's memory width. The Pane waiter checks that the reported number of available memory units multiplied by the declared per-file memory is at least the same 3,072 MB it requests from the broker. It still checks registration, platform, pressure, source cut, two fresh samples and cache writes. This is a conservative forecast, and the broker retains final admission.

The new SQLite-backed fixture rejects a one-unit worker, absent or invalid facts and a stale source cut. The managed harness passed all 12 tests after the new fixture reproduced the missing guard. Scoped whitespace checks passed. The previous waiter exited before its successor started, so no duplicate fleet operation was submitted.

Owner PID 61334; awaiting real cache writes and a caught-up macOS worker

The successor is awaiting fresh eligibility. Dev and the local native suites remain active and end-to-end verification is open.

### Dispatch when backing capacity fluctuates around reserve

The 17:47 cache successor continued accepting writes while sample-by-sample backing space crossed the reserve in both directions. An authenticated sample at 17:49:44 UTC counted 6,410 accepted writes while another instantaneous measurement sat below reserve. The first memory-matched waiter had acquired no worker because capacity fluctuations reset worker evidence between polls.

The revised watcher samples worker readiness whenever writes have recovered, retains the two-sample worker requirement, and makes a separate authenticated cache query immediately before dispatch. It still requires a genuine accepted write and strictly positive effective space above reserve at that last check. This removes the prior requirement for two simultaneous storage and worker observations across the full polling interval. The replay fixture failed before the change and all 13 recovery-harness tests passed after it. Scoped whitespace checks passed.

I stopped the previous read-only watcher only after verifying its exact process and confirming that its log still had no dispatch. It ended before the successor started. Owner PID 87432; awaiting real cache writes and a caught-up macOS worker

### Worker reserve included

The fresh-dispatch watcher submitted the Pane operation to g1-m17. The worker accepted the transport, then declined before running the file with the typed `no-headroom` fault. It reported 899 MB available against 4,096 MB needed. The Repo worker computes that floor from the operation's effective budget and the allowance it must keep free. The earlier waiter only compared the nominal 3,072 MB request.

The signed census now reports the required memory using the same operation catalogue and reserve policy as the worker. The Pane waiter checks it against reported memory width. The revised SQLite fixture failed before the change, then all 13 recovery-harness checks and scoped whitespace checks passed. Live queries returned the policy-derived 4,096 MB. A candidate with only one 1,536 MB unit now fails this gate. Race-dependent worker admission is still authoritative.

The prior waiter returned a terminal failure before the successor was started. Owner PID 1002; awaiting real cache writes and a caught-up macOS worker

The Linux watcher independently submitted its two-file browser preflight to g1-m04 after the cache recovered. It is responsible for validating the worker result before submitting the browser journey.

The Linux preflight then ended with exit 2 and a typed `fleet-store-full` fault. The content store returned HTTP 507 during upload, before any worker test verdict. The partial diagnostic reported 11.66 GiB free with a 9.91 GiB hard reserve. No browser operation was submitted. Accepted writes in the cache status prove that some objects are admitted. The attempted preflight upload still lacked sufficient space.

### Broker worker selection

The waiter using the policy-derived reserve confirmed g1-m11 twice and then received a terminal broker fault because the worker pinned in the request was no longer eligible. It performed no test. The next watcher retains the signed macOS capacity check and fresh cache sample, then submits with `--on any`, `--platform=darwin-arm64` and the policy-derived headroom. Repo can use the best available compatible worker and retry its defined pre-execution declines. The watcher requires the actual answering worker's signed operation result and rejects a placeholder worker identity. The broker-targeting fixture failed before the change, then all 13 harness tests and scoped whitespace checks passed.

Owner PID 22482; awaiting real cache writes and a caught-up macOS worker

The Linux upload's diagnostic text comes from the cache admission report that describes physical free space and the active cache cap. The remote operation truncated the cap portion, so it remains unclear whether that particular upload needed more backing space or reached its active CAS cap. The refused object was not present at the requester's local CAS path. The retired Linux attempt had no test verdict and remains unverified.

### Bounded retries on confirmed admission faults

The broker-selected macOS attempt reached g1-m01, which declined for memory. The broker continued and ended with a typed `fleet-store-full` fault and HTTP 507 during content upload. Its diagnostic came from an invocation that began before the new detail-preservation source was published. It produced no signed test verdict.

The new waiter can make up to three broker attempts for confirmed pre-execution memory or storage refusals. It does not retry unknown timeouts or failed test assertions. A storage refusal advances the write baseline, so a retry needs further accepted writes plus a fresh headroom check and renewed worker evidence. Each attempt writes distinct result files. All 15 recovery tests passed, including a replay that prevents a second submission until the cache accepts additional writes. Scoped whitespace checks passed.

Owner PID 53832; awaiting real cache writes and a caught-up macOS worker

The local managed source-snapshot dry run terminated with exit 137 after reaching the source-snapshot scan. Its output report remained empty, and no removal was requested. The native Cargo owners were still active.
