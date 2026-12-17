# XLSX status and development throughput

Snapshot at 19:37 UTC on 12 December 2026.

## Verified progress

- The isolated XLSX Base library passed native typechecking. A subsequent build also compiled the library with the mounted fixture and entered test compilation. One native packet exercise completed 1,301 quoted turns with zero fallback. A separate native route-episode test checked that closing and restarting a route invalidates a same-valued old result.
- Native directory tests exercised 16,384 entries under eight-unit grants, including cancellation, release, and exact capacity. The routed scalar and duplicate-selection work also has Rust and SQLite comparisons.
- The reusable indexed field owner and its public framework facade passed native typechecking. The schema comparison passed an independent oracle across 39 cases. The native bytes and fallback text alias wrappers are staged. Their integration and runtime retirement still need native verification.
- The smaller mounted clipboard target preserves all ten clipboard tests. Its first run exercises a mixed paste with vacant cells and formulas, a single history edit, undo, redo, export, and reopen. It was still compiling as of this snapshot. openpyxl independently verified the fixture semantics.

## Problems and recovery

- The monolithic mounted test waited 789 seconds on a memory-grant expansion. The test binary was estimated at 4,896 MB. I canceled that specific run and moved the clipboard tests into a smaller integration target using the same harness. The replay is rebuilding after managed reclamation removed an idle cache lane.
- Repeated projections made bounded packet reads too expensive. The product candidate retains authenticated fragment and payload aliases. The existing JSON driver also had a nine-unit initial-turn path under an eight-unit grant. The planned split gives the driver its declared turn and pays for the parent's phase change separately.
- The local fleet worker was reported retired with synchronization disabled. I used isolated overlays and the normal native toolchain. The changes and validation receipts are preserved in the XLSX ticket. The shared product source has not received this staged set, and fleet convergence is unverified.

## Completion gates and estimate

1. Obtain the result of the mounted mixed-paste test and run the complete mounted clipboard target. A compilation result comes first. The current disk watermark can force rebuilds, so this is a build-dependent estimate rather than a clock deadline.
2. Finish the incremental packet integration. Verify admission and cancellation at eight units, exact retirement of aliases, and advancement into worksheet placement and history publication. The larger remaining unknown is independently paid worksheet authority and source issuance through the real worker.
3. Validate the integrated editor path and run the spreadsheet performance and cross-platform gates. Reconcile against current peer source before promotion. There is no defensible ETA for all XLSX features until the mounted build and end-to-end gates report. This ticket has verified specific pathways and does not establish feature completeness.

## Resource use

This host has 10 logical CPUs and 16 GiB RAM. At the sampled checkpoint load was 4.75 and the governor reported normal memory pressure, 2,797 MB swap in use, and 8.58 GiB free disk below the hard reclamation watermark. The narrower Cargo lane had one job and approximately 1.6 GB reserved, with no pending grants at the sample. Three agents completed parallel implementation and audits and are assigned independent follow-ups. A second heavyweight build would compete for cache disk and risk evicting current inputs, so independent work uses small checks, existing receipts, and read-only audits. CPU capacity was available at this checkpoint.

## Long-term improvements

1. Keep clipboard and other mounted workflows in small independent integration targets with a shared harness. Track cold build time, warm build time, and peak RSS per target. Give the build scheduler measurements per target and publish a deadline when an in-flight expansion cannot be satisfied.
2. Make cache reclamation report immediately when its goal is unattainable. Use reclaimable-byte estimates and backoff for repeated futile cycles, protect active lanes, and make verified build outputs reusable across workers with identical toolchain and source digests.
3. Use small contract fixtures for every resumable state-machine boundary. Replay at the minimum grant and cancel after each publication boundary. Run language-neutral workbook fixtures and independent OOXML oracles on every relevant change. Reserve mounted tests for verification through the actual editor, history, and export entry points.
4. Make fleet handoffs carry source preimages, resulting hashes, owners, and validation receipts in a machine-readable manifest. Verify the destination before replay, and accept a handoff only after an acknowledgement. Surface stale worker protocols and independent native fallback in the tool catalog.
