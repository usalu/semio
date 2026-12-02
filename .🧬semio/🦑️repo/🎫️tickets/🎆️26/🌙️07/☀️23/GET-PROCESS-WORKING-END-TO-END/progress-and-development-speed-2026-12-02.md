# Process Progress and Development Speed

## Progress as of 14:26 CET

The older published pair passed all 349 machine steps with zero console errors. The test covered imports, machine placement and updates, and Undo after placing a capability on the edited saw. The last Undo took about 29 seconds and restored the four-step model while keeping the edited saw. A separate 31-step focused World run passed real face picking and drag, hover, camera, and timeline reorder. The longer World run exposed a utility state failure after Cut, Drill and Attach. The full History run exposed an Inspector failure after a face had already been selected successfully.

Both fixes are in the sealed source being built. The Inspector resolves a canonical face to its owning stock for display and keeps the selected face available to interaction. The Process command uses the same Select default as the viewport when the host supplies a view with an empty utility slot. The isolated Rust and independent JavaScript checks passed 13 stock cases and six utility cases. The new mounted Rust tests and the complete browser scenarios still need to run against the rebuilt artifacts.

The earlier archive close failure was traced to an unread ready `LocalQuery` reply that prevented close from draining. The repair consumes that reply and preserves the funding checks. The older-pair focused Firefox replay restored the archive and viewer/editor state. It captured two startup StreamMux errors during an observed preview suspension. The final gate requires a clean run and keeps the native close and funding laws in scope. The direct TypeScript acceptance passed 11 tests and the separate route oracle covered 34 routes. The standard graph-based TypeScript entry stalled during fallback.

## Completion estimate

**Plan on 17:00–19:30 CET on December 2 if the remaining gates pass on their first run.** This is an estimate based on measured local runs and current compiler progress. It excludes time for a new product fix and component rebuild. A repeat host cancellation or a new defect would push the finish later.

| Remaining work | Planning range |
| --- | --- |
| Finish Process and Robotic builds, publish both and verify activation | 35–75 minutes |
| Run all 19 Firefox scenarios and three World chains on the verified pair | 45–80 minutes |
| Refresh and verify both descriptors, run native Hub, archive and Process3D tests, close the ticket | 45–120 minutes |

The Process compiler started at 13:47 CET and has reached over 630 compile records without a Rust error at this checkpoint. The artifact still has to link. The preceding Robotic build took about 24 minutes. The largest single machine scenario took roughly 16 minutes. Native timing has the widest range because linking has already been interrupted under memory pressure. A staged native run beneath one retained grant is ready if the monolithic run is cancelled again.

At 15:02 CET the Process build completed in 74 minutes and 56 seconds with 756 compile records and a 295,882,939-byte raw WASM. The Warden observed a 4,974 MB peak under the 2,560 MB grant. The log shows many shared stdio format and model crates in the graph. That makes the Process component a useful first sample for measuring dependency fan-out and identifying which format handlers need to link into each component.

The first product checks to watch are archive restore, History face inspection and World face drag after placement. For infrastructure, the likely problems are another memory cancellation during linking or a preview suspension during Firefox startup. The runner preserves the original verdict and can retry a proven transport interruption under the same published identities. A reproducible product failure would require a repair and a fresh candidate.

## Resources in use

The host has 10 CPU cores, 16 GiB physical memory, about 28 GiB of occupied swap and about 12 GiB free disk at this checkpoint. Cargo is running under a 2,560 MB grant with one build job. Earlier larger overlaps led to compiler and Firefox cancellations. I queued the new build while the old machine run was active, then retired its preview as soon as the real machine result was written. The build started after that grant could fit. The browser suite groups light and heavy scenarios under retained grants so it can spend more time running tests and less time reacquiring capacity.

Terra High agents handled execution work including the utility repair, archive diagnostics, native waiter correction and ticket file reconciliation. Terra Low agents independently audited test changes, proof coverage, disk candidates and fleet readiness. The fresh fleet preflight could not verify a usable idle worker. Local execution is running, and starting duplicate heavy jobs or raising Cargo concurrency here would risk turning progress into swap or another cancellation.

## Long-term improvements, in priority order

1. **Reduce rebuild fan-out and share exact artifacts.** Measure which shared crates invalidate Process, Robotic and native tests after an editor-only edit. Keep stable schema and protocol crates small, and depend on focused interfaces so changing convenience code or a high-level helper does not invalidate every consumer. Move independently operated plugin components to independently built units where the runtime contract permits. Start with a dependency and feature audit for the shared value and Store crates and an edit-to-preview benchmark. Key shared artifact reuse by the sealed inputs, target triple, compiler, flags and feature set. Store that evidence with the cached output. Track compile misses, rebuilt crate count and warm edit-to-preview time.
2. **Make fleet dispatch fast to verify and safe to fall back.** Offer a bounded status query for ready workers, toolchains, resource capacity and the exact snapshot they can consume. Dispatch independent WASI builds and native test stages to eligible workers using immutable inputs, and return build or test receipts under the same identity. Keep a bounded fallback to the local path. On each host, admit work by measured resident memory, memory pressure and swap-in rate as well as requested reservations. Track status latency, dispatch-to-start time, cache reuse, fallback rate, host cancellations and useful work completed per hour. Benchmark throughput before increasing concurrency on low-memory machines.
3. **Run acceptance once per artifact identity and resume at the failed case.** Keep independent scenario receipts with exact source and publication digests, step lists, errors and completion status. Preserve all required coverage and the three repetitions that target the World race. Use fault attribution to retry a proven transport failure independently of a product failure. Separate browser startup, preview suspension, admission wait and scenario time in the results. Publish the acceptance plan and per-case locations together so the next agent can resume without reconstructing the session from logs.
4. **Reduce repeated native linking.** Benchmark sharing a single Process3D editor integration binary with named law modules and per-law filtering. Keep the same test inventory and workspace feature graph. Check whether descriptor generation can depend on a smaller manifest and schema graph while retaining freshness tests in the real components. Keep platform linker configuration in the repo’s tool registry so the same command applies the appropriate settings on each host. Track link time, peak memory, executable size and the number of large binaries relinked by an isolated test edit.

The first useful measurement is the median and slowest edit-to-preview cycle for an editor-only change and a shared schema change, with time attributed to admission, compilation, linking, publication and test startup. That breakdown gives a baseline for deciding which architectural split or cache improvement pays off first.

Later in this run, a preview cancellation caused six cases to exit at receipt preflight without producing a scenario report. Exact per-case receipts let the recovery preserve 11 passes, replay the eight unresolved cases and reach 19 clean scenarios. The remaining World chain can also run independently while the other two clean chains stay valid. This gives a concrete test for a reusable acceptance coordinator and for keeping the preview and its dependent scenarios in the same execution plan.

[Acceptance evidence and current checkpoints](acceptance-resume-2026-12-02.md) · [Independent test audit](cut9-test-change-audit.md) · [Native retained grant](native-workspace-retained-grant.md)
