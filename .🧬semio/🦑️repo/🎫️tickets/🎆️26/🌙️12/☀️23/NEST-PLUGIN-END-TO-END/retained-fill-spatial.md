# Retained Fill Remaining: spatial integration

`SpatialNester::step` already retains the portfolio, cursor, best layout, and incremental reduction preparation. It accepts a yield callback and reports `Advance::Exhausted`. `Nest3dSolve` and `Nest3dNestSession` show how to own and advance it across calls. No additional engine wrapper is required.

A retained fill should capture the problem and linked meshes, pin every starting placement, apply waiting reservations with `amend_exclusions`, then step across host ticks. Finish when every eligible copy is placed or the engine is exhausted, and derive guarded Waiting-to-Placed changes from the current head. Rebinding and cancellation must prevent stale results from applying. The current `FILL_QUANTA` loop discards its engine after 256 yielding steps; it is not an exhaustion condition.

`SpatialNester::new` validates and builds its model and warm layout synchronously. A retained stepping loop alone does not make initialization incremental. `step` yields between units and incremental judge preparation, not inside every unit.

## Warm-start setup

Spatial initialization now indexes retained warm bodies once in a `BTreeSet` and uses membership lookups for each lane queue. The former filter searched every warm body for each queued copy, giving quadratic comparisons when warm and candidate counts grow together. The index is formed after pruning so rejected free copies stay eligible. A JSON-backed regression checks that a conflicting free warm copy is pruned, requeued and eventually placed.

The focused `repo test-rust` attempt could not start a compiler lane because the host had 6.0 GiB free below the 8.0 GiB gate. The regression remains unverified; blocker g1-m01-122 records the failure. No wall-clock speed measurement was obtained.

## Spatial publication guard

Spatial fill captures a packing source at preparation, representing rules, all inventory, placements and waiting reservations through individually hashed canonical rows. Its copy-state event refuses admission against any changed packing input. The inverse intentionally carries only per-copy and referenced-inventory guards, allowing undo after unrelated edits. A Rust regression covers stale placements, inventory, rules and another reservation, plus undo; its digest is compared with a Python `hashlib` oracle. The Python mutation oracle's existing 30 cases pass; the Rust test could not start while waiting for repository capacity and was cancelled after 110 seconds.

This guard is checked when evaluating the mutation. A previously computed sparse diff is base-specific; its apply path does not repeat the packing guard. Typed-operation publication separately compares the captured full canonical revision and generation to the live head. The general diff algebra collapses ordered changes, so attaching a single intermediate-head guard to an absorbed diff would reject valid sequential composition.

## Incremental spatial preparation

`SpatialNesterPreparation` owns setup across calls: one unit expands one instance or advances one part; once inventory expansion finishes, one unit constructs a lane. The callback yields between units and dropping the preparation cancels it. `SpatialNester::new` uses the same path and drains it synchronously. A slice-equivalence regression compares the encoded constructed and advanced solver at slice sizes 1, 7 and 64.

This does not make all setup bounded: validation, model construction, warm-layout pruning and initial publication remain synchronous, as do an individual lane's sort, subset prioritization and load replay. Use the primitive as an incremental step toward fully resumable setup, not as evidence that the full constructor is nonblocking.

The focused preparation test did not compile or run: `repo test-rust` refused to start a compiler lane with 5.9 GiB free below its 8.0 GiB gate (blocker g1-m01-122).

## Incremental warm geometry

Spatial preparation retains the original warm placements and converts at most one into engine geometry per step, including a separate step for duplicate rows. Progress accounts for these rows and for finalizing the warm start. Unknown instances and stock still fail at construction; validation and the initial copy therefore remain synchronous. Warm sorting, pruning and start-index construction are still a synchronous finalization step, and individual lane builds remain synchronous. The regression checks unit progress, duplicate behavior, eventual encoded equivalence and immediate invalid-ID refusal.

The warm-row regression did not run: the compiler gate again refused the lane at 5.9 GiB free against 8.0 GiB required (blocker g1-m01-122).

## Incremental warm-load replay

Spatial preparation now retains an unloaded search lane and replays one warm body per setup unit. `Load::replay_one` is also used by full replay, preserving its insertion order and contact calculation. The preparation no longer builds and discards a fixed-body load before replaying the warm start. Progress includes lane creation and each replay, crediting bodies omitted by warm pruning.

A focused regression checks per-unit progress and the final encoded solver; `repo test-rust` could not start a compiler lane because 5.8 GiB was free against the 8.0 GiB gate (blocker g1-m01-122). Individual replay units still perform nonconstant support and geometry work. Model initialization, warm sorting/pruning, queue sorting and final publication also remain synchronous.

## Indexed fixed-copy filtering

Each spatial search lane now builds a local ordered set of fixed IDs and tests queue candidates against it. Previously it linearly scanned every fixed body for each candidate, before subsequently filtering warm-start bodies. For the regression vector (32 copies, 16 fixed), the old filter performs 392 equality comparisons per lane; the new path performs 32 set membership queries after building its index. Filtering is performed before the same seeded ordering, preserving its RNG input sequence.

A language-neutral vector covers fixed, dragged and removed copies; Python set difference agrees with its expected eligible IDs. The Rust regression compares ordered queues and generator state with the old linear reference for four lanes. The focused Rust test was refused before compile at 5.7 GiB free below the 8.0 GiB gate (blocker g1-m01-122).

## All-fixed warm pruning

Warm pruning now returns immediately when every candidate is fixed. The prior algorithm retained every fixed body, including over a volume cap, and discarded violations involving only fixed copies; therefore geometric judging could not change this result. A local ordered ID set detects the condition without a quadratic membership scan. This avoids judging all-fixed warm layouts, the normal spatial fill case. Mixed fixed and free layouts still use the full judge.

A language-neutral vector checked by an independent Python box-intersection calculation covers conflicting fixed bodies and a conflicting free body. The Rust regression additionally checks that all-fixed pruning creates no cached judge solids or pairs, and that mixed pruning still judges. `repo test-rust` was refused before compilation with 5.8 GiB free below the 8.0 GiB gate (blocker g1-m01-122).

## Progressive 3D fill ToolRun

Idle Fill Remaining starts an automatically finalized spatial fill run. The job captures linked meshes, prepares and advances the solver across turns, publishes progress and partial layouts, waits for held gestures, restarts on document changes and emits bounded guarded copy-state operations as one ToolRun finalization. Revalidation checks the complete packing source, exact copy transitions and current linked geometry. The fill is registered with the host's linked-child input watcher, so child changes restart it and discard provisional output. An already-running ordinary Nest run keeps its previous Fill behavior.

A language-neutral fixture covers an authored placement, one eligible copy and one reservation; Python independently confirmed the inventory and box capacity. Rust tests were added for incremental work, guarded publication, undo, stale edits, hold/rebind/close and linked-child registration, but native tests have not executed: `repo test-file` could not obtain a source snapshot below its 13.5 GiB hard watermark, and `repo test-rust` waited over 220 seconds for memory admission and was cancelled without running. `repo limits` reported no overages in the new run-crate modules. Initial problem compilation and mesh capture, packing hashing, warm finalization, per-lane ordering, per-body geometry work, and final revalidation remain synchronous.

## 3D package boundary proposal

A previous `repo limits` read reported the top-level artifact at 348,904 / 262,144 source bytes and 4,798 / 4,000 active lines. The existing run crate already owns problem, nesting job, scene and the IO implementations; top-level IO reexports those. A presentation component can own viewer and examples while depending on mut-any and the run crate, exposing their schema, scene and IO roots. The top-level artifact then depends on that component. Existing test-only editor references in the example outcome test and viewer scene test must move to top-level integration tests or be rewritten against run APIs to avoid a cycle. Measure both compilation units after extraction. No package split was made in this pass.


## Incremental warm ordering

Spatial preparation inserts each free warm body into an ordered map using the existing total floating-point Z order and instance tie-break, then drains one body per yielding setup step. Fixed bodies retain input order. The synchronous constructor consumes the same preparation to completion. The JSON fixture is checked against an independent Python sorted reference, and the Rust regression checks stepwise progress, ordering, and constructor equivalence. Mixed-layout pruning, model validation, lane ordering, and finalization remain synchronous.

Verification: independent fixture reference passed; `repo limits --language=en` on the spatial engine reported 3810 / 4000 active test-host lines and no units over limits. Native compilation and tests were not run in this pass because another capacity-heavy verification was in progress.
