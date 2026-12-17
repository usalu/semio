# XLSX Progress and Production Readiness

December 13, 2026, 21:07 CET.

## What works today

An earlier macOS browser smoke exercised paste, undo, redo and save, and Calamine independently reopened the saved workbook. The integrated array-replacement path still uses repeated worksheet scans. The faster candidate remains isolated from product source while this origin is stale. No production compile, mounted editor result, or user-path benchmark certifies the candidate.

The candidate joins staged work on ordered worksheet placement, occupied and vacant row handling, mutation retirement, bounded comparison, publication, and canonical inverse. A qualification fix returns the exact frozen worksheet to the normal decision before retiring two temporary aliases. Final close still owns the original aliases and performs their paid retirement. The test exercises cancellation around both aliases and confirms the same worksheet returns. Twenty focused Rust checks passed in run `20261213T200454887Z-95894-f7b3h`; lxml and openpyxl independently confirmed no-op and formula output. The changed-publication close sequence also passed a focused Rust test with modeled Store effects, including same-loan recovery, settled fences, source mismatch, and release. Earlier publication and canonical inverse tests passed ten cases with modeled admission and independent package reopening. [Earlier publication evidence](xlsx-qualified-publication-dec13.md).

The forward quote now borrows the same draft, worksheet root and sheetData that a paid edit uses. The 17-test ingress fixture passed in `20261213T200822996Z-98279-ej7ls0`, including identity checks against the paid projection and refusal of unrelated or restore sources. The fixture uses selected native worksheet code with modeled framework effects.

## Problems and recovery

- The live retained mutation router supplies original retirement loans only during close. Normal decision and inverse supply no loan. The staged worksheet handback removes that dependency for the two comparison aliases. Native retirement behavior for displaced worksheet XML, rows and journal entries still needs a focused probe before choosing their ownership boundary.
- The local retained decision has live admitted and refused variants. The candidate's unchanged decision and durable undo handling still need to reach a trusted source revision and pass replay tests.
- A Repo-native scratch overlay build is available. I ran an isolated prototype Cargo check of Store preparation using an unchanged root manifest stage. The generated schema digest checks indicated differences and the producer stopped before compiling because 1.9 GiB was available against its 8.0 GiB floor. The run was `20261213T200049969Z-93209-4uzm2b`. Four collector passes reclaimed zero bytes. I removed the scratch overlay from that run and verified deletion. The host later showed 3.52 GiB free, below both the reported replica reserve and the build producer floor.
- This is g1-m11, which is on the coordinator's affected list. The daemon runs as PID 8856. The store marks the origin retired for stale-base publishing, shared-source trust is blocked, and the staged daemon self-check reports a missing native unlink module. I preserved local staged work and recovery state and left shared product source untouched. Coordinator availability alone has yet to produce a trusted local revision. The earlier remote attempt returned Unauthorized and its incomplete fleet view reported zero ready workers. There is no verified point where a restart here would complete the staged upgrade.

## What remains and timing

From a trusted revision, build the real Store preparation and resolve the native retirement and unchanged-decision contracts. Then run one mounted paste, undo, redo, save and independent reopen smoke. Aim for the first working session after a trusted worker admits the build, conditional on what the first native compile finds. A failed native compile gives a better estimate once it identifies the remaining integration work. There is no reliable date for full XLSX readiness.

Release verification still includes formula, error, rich text, shared string and package-preservation round trips; cancellation and short disconnects; language and keyboard accessibility; and the macOS, Windows, Linux and devcontainer matrix. Measure median and p95 edit time, peak memory, cancellation latency and scaling with workbook and paste size in the actual editor. Focused fixture success cannot supply those measurements.

## Resource use

This pass used three agent lanes in parallel for Store authority, native callback audit, and changed-publication close. The coordinator ran local focused tests and the independent package checks. The host reports ten logical CPUs and has 16 GiB RAM. I have no continuous CPU and memory utilization trace for this pass. Disk admission and trusted build inputs constrain throughput. With no eligible remote execution verified, additional compiler processes would hit the same admission gate.

## Long-term priorities

1. **Build from a trusted source digest on every worker.** Make Repo seal and expose an immutable snapshot with its exact source closure, and key build inputs and results by that digest. Install a candidate replica daemon only after its self-check passes. Allow publication only against a verified source preimage. Keep unpushed work in recoverable storage, including across restart and retirement.
2. **Reserve scratch capacity before staging.** Put reproducible build cache and scratch on a volume distinct from replica recovery data. Admit jobs against measured disk and memory peaks, then size worker storage for the intended concurrency. Track queue wait, time to first result, restored cache bytes and actual reclaim. Test high-water behavior under concurrent builds and replication.
3. **Run one contract corpus through the real product.** Use the same language-neutral fixture IDs for fast logic checks, native Store tests, and mounted editor runs. Verify saved workbooks with independent readers. Dispatch affected checks automatically during development and run the cross-platform matrix on trusted workers. Record the source digest, duration, peak memory and failing fixture ID with each result.
4. **Give retained Store transitions explicit custody.** Specify which phase can borrow originals, which phase can retire them, how cancellation hands state back, and when publication and inverse become visible. Exercise the protocol in one production-compiled vertical slice before extending it across parallel feature lanes.
5. **Make agent handoffs verifiable.** Store changed paths, expected preimages, fixture IDs, artifact digests and unresolved dependencies in a small ticket manifest. Keep payloads in the artifact store and put short references in tickets. A returning coordinator can compare the candidate to current source and schedule the needed checks without reconstructing the conversation.

[Earlier development-speed and host measurements](xlsx-progress-development-speed-dec13.md).
