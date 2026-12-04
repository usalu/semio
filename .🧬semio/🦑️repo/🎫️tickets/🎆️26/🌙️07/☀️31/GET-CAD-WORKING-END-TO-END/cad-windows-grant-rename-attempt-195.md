# Windows grant rename attempt 195

The g1-m05 readiness receipt records EBUSY reference bfae4c09 during the atomic replacement of a grant format file. The stack and process-only temporary suffix identify the previous writer: `writeGrantV1` called `writeJson` directly. Attempt 195 remains in backoff with nextAttemptMs 1796299608567; the receipt does not establish that the next attempt has used current code.

The current live host-capacity gate already stages an exclusive random-suffixed file and retries the grant rename through `retryOnConcurrentEditV1`, with Windows busy classification, cancellation and repeated owner checks. Generic status `writeJson` still uses a direct synchronous rename, but this terminal does not establish failure of another caller. The Windows lease owner also provides a bounded cancellable sharing-violation retry. No files outside this note were changed and no worker was started.

At 12:00:58 UTC, attempt 195 remained in backoff; the next scheduled attempt is 12:06:48.567 UTC, so adoption of the newer writer remains unproved. Windows memory was calm in observe mode with 10,331 MB available. Linux g1-m04 workspace attempt 49 remained held by its enforcing warden for `swap-free` (770 MB free swap and 8,542 MB available RAM); two granted subjects were suspended.

At 12:07:07 UTC the backoff had expired and the receipt showed tools running, exit null, empty tail, with attempts still 195. Fresh containment reported 9,844 MB free and six registry entries belonging to other owners. The tools log remained the prior failure; no current source identity or successful grant admission was yet published.

At 12:08:39 UTC the running tools retry reported admission of a 2,381 MB command and entered build source and implementation-source admission. C: free was 16,654 MB. This proves admission progressed past a grant publication, but the receipt does not identify the writer source digest; adoption of the corrected implementation remains unproved.

At 12:19:46 UTC the newest published tools record was around two minutes old and showed pinned Tectonic verification at 325 of 1,800 seconds, outer command at 583 seconds, and 19,150 MB free on C:. The published readiness record still showed tools running; no newer failure or exact platform-preflight terminal was found in the sampled ticket logs.

At 12:25:34 UTC Tectonic verification had completed successfully after its 724-second marker; subsequent wasm-pack, wasm-bindgen, trunk, cargo-nextest, cargo-llvm-cov and chromium pins matched, and compiler-helper preparation had started. Readiness supervisor PID 41440 explicitly adopted the existing tools stage without restarting; it remained running and not ready. C: had 17,990 MB free.
