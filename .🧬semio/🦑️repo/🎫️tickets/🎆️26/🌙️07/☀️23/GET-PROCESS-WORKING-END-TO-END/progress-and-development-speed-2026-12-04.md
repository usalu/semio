# Process Progress and Development Speed

Status sampled December 4 at 19:51 CET.

## Progress and finish time

V11 has four of five raw WASI components built and verified against the held source. The passing proofs cover 7,905 authored Process inputs and 4,305 each for Robotic, Wood and Concrete. Metal is the final component and is waiting for its 2,560 MB grant. The browser plan has passed preflight for 1,187 steps in 30 scenarios with 50 fixtures. Firefox, mounted Viewer and Chromium still need to execute on the V11 publication. Local native laws, matched Viewer archives and signed Linux and Windows results also remain open. The source-cut dev launcher is live and port 6022 returned connection refused. [Acceptance checkpoint](full-feature-acceptance-2026-12-03.md)

There is no reliable completion time while memory admission and operating-system worker eligibility remain uncertain. The earlier Metal build finished in 30.57 seconds after admission. The current Wood and Concrete builds finished in 34.35 and 55.89 seconds, and Concrete had already waited at least 75 minutes for admission. Those timings suggest a short Metal compile if its cache is warm. They do not predict when the admission will clear, the previous cold run will end, or the remaining tests will finish. After Metal, the publisher verifies all five artifacts, waits for predecessor custody release, publishes and verifies the activation, and starts the browser gates. The remaining predecessor is the V10 cold check, which still has a live scheduler child. [Material timing evidence](v11-material-component-links-2026-12-04.md) · [Publication custody](v10-predecessor-custody-2026-12-04.md)

## Problems found and fixes

| Problem | Fix or next proof |
| --- | --- |
| Optional remote compiler attempts consumed over 38 minutes across 14 measured intervals during an earlier native Viewer run. | Definitive storage exhaustion now ends optional upload retries early. Failed input probes cancel sibling requests and wait for cleanup. Four focused suites passed 26 tests. |
| Memory-refused compiler attempts could teach the scheduler a local compile time that included remote and admission waits. | Placement now learns the successful local attempt duration. A remote result preserves earlier learned local cost. Ten focused tests passed. |
| Materials repeatedly paid the admission cost for brief cached compiles. | New builds share one authenticated reservation across the four extensions when their budgets fit. The running V11 shell retains its original sequence. |
| Firefox startup and publication verification failed during recoverable runtime interruptions. | The runner now checks required startup protocol results, carries explicit failure receipts, and can retry a matching authenticated Warden interruption. The current V11 browser matrix remains to be run. |
| The older Chromium controller selected its fixture before a long wait and failed on later live drift. | New controllers select after prerequisites and send pinned bytes and SHA-256 through Chromium. Both browser-free suites passed. The current controller was already running. |
| A single scheduler incident lost 14 tickets around the same timestamp. | Native and TypeScript scheduler liveness policies now agree on verified queue and owner protection. Eleven focused shared tests passed. The native Rust test still needs compilation and execution. |
| The V11 native Viewer runner and browser cut differ in six files. | One changed framework helper is in the actual 21-law native test closure. An independent snapshot capture now rejects mismatched digests before starting a child. Two focused tests passed with 13 assertions. The full Viewer launcher and real native verdict are pending. |

[Optional offload](offload-fast-failure-2026-12-04.md) · [Compiler timing](cargo-local-cost.md) · [Extension admission](extension-build-batch-design-2026-12-04.md) · [Firefox verification](firefox-startup-fail-closed-2026-12-04.md) · [Chromium fixture](chromium-preload-custody-2026-12-04.md) · [Scheduler recovery](scheduler-mass-pause-recovery-2026-12-04.md) · [Viewer source comparison](v11-native-viewer-source-comparison-2026-12-04.md)

## Resource use

The host has 10 CPU cores and 16 GB of RAM. At the sampled instant it reported load 9.02, 2,795 MB available, 7,747 MB in swap, five managed grants and five waiters. Warden reported a compressed-memory hold with zero reachable admission budget. This is a point-in-time measurement, and load is a count of runnable or waiting work rather than CPU utilization. I am using parallel live acceptance lanes and separate agents for implementation and read-only audits. I am limiting concurrency for large local compiles to admitted reservations because another compiler or browser would compete with Metal. The two signed native watchers are live. Neither Linux nor Windows has an eligible workspace-ready worker for this request. [Fleet evidence](signed-v11-native-source-2026-12-04.md)

## Long-term priorities

1. Give each `repo` action a stable ID, an immutable input receipt and timings for admission, compile, link, publication and test stages. Deduplicate identical live requests and let a second agent attach by ID. Start with one Viewer test and the descriptor freshness check.
2. Add a fast affected-owner path with explicit source and generated-input dependencies. Require zero rebuilds on an unrelated replica edit, correct invalidation after shared schema changes and the same exact named verdict as the complete gate. Carry compiler provenance through both native tests and WASI publication.
3. Run acceptance as a resumable dependency graph. Publish artifacts once, pin scenario and fixture bytes, and persist each validated verdict independently. A failed or interrupted browser case should rerun from its last valid prerequisite without rebuilding unchanged components.
4. Improve scheduler and fleet placement from measured bottlenecks. Batch short builds under shared reservation custody, keep liveness policy consistent across writers, and report worker readiness by platform and source generation. Add filesystem inode demand to fleet capacity accounting and keep optional offload failure bounded.
5. Measure edit-to-verdict p50 and p95 on cold, warm, unrelated-edit and shared-input-edit paths. Use the resulting critical path to choose which crates, generated inputs or linker stages to split. Track useful work completed per host-hour alongside admission delay and peak memory.

[Detailed implementation roadmap](development-speed-roadmap-2026-12-03.md)
