# XLSX Progress, Delivery Outlook, and Development Speed

December 13, 2026, 22:54 CET.

## What works today

The existing macOS editor passed a smoke run for paste, undo, redo, and save. Calamine reopened the workbook. The existing array edit still rescans worksheet data. There is no mounted editor benchmark for the faster candidate yet. [Prior smoke and release matrix](xlsx-status-development-speed-dec13.md).

The staged path keeps the exact pending Store decision and its original inputs across suspension. It retains the decision until the Store takes it and retires an unclaimed diff before its diagnostics when cancelled. It also carries the item's minimum count through the native grant and rejects a deficient grant before execution. Six staged-owner tests and two extracted native recovery tests passed. These checks cover narrower contracts than a production build. [Patch and test receipts](xlsx-store-decision-handoff-dec13.md).

The live-path audit found the next integration gap. The real Store already preserves the pending callback, but its decision dispatcher drops the original loan that the new array implementation needs. Edit and Replay source plumbing are being staged in parallel. The integration also needs the real array registration and durable unchanged decision. Shared product source was untouched on this worker. The staged candidates and replica recovery material were preserved.

## What finishes next and when

The next deliverable is one production-built path through paste, undo, redo, save, and independent reopen on a trusted source revision. The first eligible native build will test the combined Store contract and the array registration. Earlier XLSX build samples took about 2–14 minutes once admitted, which bounds one observed build run, not the integration or delivery time. A delivery date depends on securing a trusted builder and seeing the first combined build result.

After that, completion requires the cancellation and reconnection scenarios, package fidelity and independent-reader checks, the accessibility and language cases, and the platform matrix. Performance sign-off needs median and p95 edit times, peak memory, cancellation latency, and scaling with worksheet and paste size on the same revision. Remaining integration risk is concentrated in carrying the right original inputs into edit and Replay, preserving a selected callback across suspension, and matching demand quotes to paid actions at their smallest accepted grant.

## Resources and convergence

Three agent lanes were engaged for the original decision audit and the PagedOneItem edit and Replay source paths, alongside the coordinator. The audit lane completed and the two implementation lanes were active at this check. Focused native fixtures ran locally after the fleet route failed to establish an eligible production builder.

The current host sample shows 10 logical CPUs, 16 GiB RAM, 7.4 GiB available memory, normal pressure, and load around 3.5. CPU and memory are below saturation. The live disk sample is 3.48 GiB free, below the 4.28 GiB replica reserve and the earlier 8 GiB production build admission floor. The fleet view shows zero ready workers in its current worker summary. Its sampled g1-m11 backlog is 28,602 events. That worker was retired for a stale source base and its staged daemon failed self-check on a missing native unlink module. Convergence remains unverified. More local compiler processes would compete for disk with the active cache collector and would not establish a trusted revision.

## Long-term improvements, in priority order

1. **Make trusted builds available independently of replica catch-up.** Admit jobs against an immutable source digest and compile on any eligible worker holding that closure. A restarting worker should validate its staged upgrade before activation, compare per-path source identities before publishing, and preserve divergent local work for recovery. Prove this with a recovery drill that restarts a stale worker while the coordinator writes.
2. **Give build scratch its own storage budget.** Separate disposable caches from replica recovery data, reserve space at admission, and warm schema and compiler inputs by digest. The local collector reports 11,745 cumulative starts, 10,301 escalations and 1,313 futile outcomes. Have collection record reclaimed bytes and apply measured backoff when a pass finds no eligible data. Track time to first native result and repeated collector work.
3. **Run one contract corpus against the model, native Store, and mounted editor.** Use stable language-neutral fixture IDs and the same expected outcomes at all levels. Reopen packages independently and record revision, test duration, p95 edit time, and peak memory. Make the fastest affected production checks available directly from Repo, with the platform matrix on trusted workers.
4. **Use one Store selection for quoting, execution, and recovery.** Give the selected operation an explicit demand, authority, original inputs, and completion receipt. Reuse that selection across fresh and suspended calls. Establish the production vertical slice first so parallel feature work targets an exercised interface.
5. **Make agent handoffs executable.** Attach source and path digests, the exact test entry point, evidence, and unresolved dependencies to each candidate. Stage cross-cutting changes as one ordered artifact so a receiving worker can verify its inputs and run the combined tests directly.

[Earlier observations and detailed verification matrix](xlsx-status-development-speed-dec13.md)
