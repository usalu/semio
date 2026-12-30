# Retained replacement world preparation

The prepared replacement model can now build its empty planar world under a logical budget. Each instance and each part gap costs one unit, followed by one unit for median-size sorting and completion. Batch world construction uses the same implementation. The prepared world is independent of the live nester; application checks the original model identity and maps the then-current placements and holds. A stale application returns the prepared replacement to its caller.

The ordering cursor for audit violations moved to the foundation crate, where its only dependency already resides. The planar verifier still uses the same ordering implementation. This reduces the planar test compilation unit below its source limit.

## Verification

- `SEMIO_TOOL_PYTHON=/usr/bin/python3 repo tools exec --light python -- '<ticket>/curve-tolerance-budget-check.py'` passed with real foundation, geometry and planar crates. The SQLite fixture independently counts instance, part and completion units. Budgets 1, 2 and 7 produced the same encoded solver and subsequent steps as batch replacement, including a pin changed during preparation, mapped stocks, and stale rejection.
- `SEMIO_TOOL_PYTHON=/usr/bin/python3 repo tools exec --light python -- '<ticket>/model-preparation-check.py'` passed the real-crate preparation, retirement, sweep, guillotine, stable ordering and collision fixtures and SQLite oracle.
- `repo limits '✏️s/🔌️plugins/🪺️nest/⚙️engine/◻️planar' --json` reported 3,923 of 4,000 active lines for the planar host test unit, with zero over-limit units.

## Boundaries

Median sorting remains synchronous within its completion unit, as does releasing its temporary size vector. Vector growth can allocate. Search and auditor construction, mapped placement replay and its geometry checks, requeueing, publication, and disposal of the replaced world are still synchronous at application. The hosted session does not yet schedule this world preparation: this is an independently tested engine seam.

## World retirement

Partial and completed replacement worlds now expose the same retirement owner. It retires partial item and size entries or completed world entries under a logical budget, then retires the new compiled model only when exclusively owned, using the existing solver model status. The previous model and mapping remain retained throughout. Empty buffers and the remaining owners still release on drop; allocator and last-owner costs are not bounded by the logical budget.

The focused real-crate fixture passed retirement from every preparation cut, including zero and completion, verifies per-call budget and expected item counts, checks model retirement waits for the world and reaches completion, and checks that the active run is unchanged. The SQLite fixture independently supplies the instance count. After the change, `repo limits` reported 3,970 of 4,000 active lines in the planar host test unit and zero over-limit units.

## Replacement replay

An owned replay cursor parks the unchanged old solver and scans it in stable fixed and free passes, one old item per logical unit per pass. Batch replay uses the same item logic. Cancellation returns the original solver and a retirement owner for the partial successor; successful completion returns the successor and a retirement owner for the old solver. Stale model rejection retains both inputs. The generic three-component score comparison moved to foundation to keep the planar source unit within its limit.

The focused real-crate fixture passed cancellation at every replay cut, SQLite's independent two-pass work count, and batch parity across budgets 1, 2 and 7 with subsequent solver steps. `repo limits` reported 3,999 of 4,000 planar host test lines and zero over-limit engine units.

Successor search and auditor initialization, per-item geometry and permission checks, final pending sort, publication and audit remain synchronous. Replay retirement owns solver worlds and can retire their models under the existing exclusivity rules; mappings, auditors, other solver state and allocations still require disposal outside those logical counts. The hosted session must schedule and cancel this cursor before this boundary benefits live replacement.

## Compile-unit headroom for the final queue

The little-endian checkpoint reader and writer depend only on foundation's refusal type, so they now live in foundation; planar users import the same module through the foundation crate. This preserves encoding and decoding while removing the codec from the planar test compilation unit. Engine limits report 3,949 of 4,000 planar host test lines, with no over-limit engine units. The focused real-crate fixture passes and checks writer output against Python's independent `struct.pack`, round-trip decoding, and truncated input refusal.

The structural split established headroom for retained queue construction; publication still performs a full audit.

## Initial solver world preparation

Initial `PlanarNesterPreparation` now retains the compiled model and advances the same world builder one logical unit between yield checks before constructing the solver. Synchronous construction drains those same stages. Its existing retirement owner drains partial world items and size entries first, then the completed model through `advance_solver_model`; still-compiling models remain under `advance_partial_model`. Warm rows continue through their existing fixed and free replay paths.

The focused real-crate fixture passed cancellation at every preparation cut, retirement budget checks, mixed fixed and free warm-row parity, and final solver encoding. The model-preparation fixture was updated for the additional yields and passed with its SQLite oracle and focused native unit tests. Planar host test source measured 3,971 of 4,000 active lines, with zero over-limit units.

Median sorting, allocation and releasing the size buffer remain synchronous within a world unit. Search and auditor initialization, per-row warm geometry, queue sorting and publication remain synchronous; retiring the owner does not bound allocator costs or all retained warm, auditor and solver data.

## Replacement pending queue

Replacement replay now scans the new world and incrementally inserts eligible items in an ordered tree, then moves one item per unit into the pending vector. The order uses the existing priority, value density, area and reverse index keys; batch uses the same key calculation. The existing session replay driver already advances the cursor one unit per scheduling quantum, so no additional runtime adapter was needed. Cancellation transfers the ordered tree to successor retirement, which drains both tree and extracted pending items before solver worlds and model.

The real-crate fixture checks ordering against an independent SQLite `ORDER BY` oracle, mixed priorities and value densities, budgets 1, 2 and 7, cancellation at every replay and queue cut, unchanged original encoding and bounded retirement. It matches batch encoding and subsequent solver steps. The model-preparation fixture and all 14 real-engine session laws passed; the session fixture uses a focused document-conversion stub. Planar host test source measured 3,971 of 4,000 active lines with zero over-limit engine units. Data-only planar pose and placement types moved into geometry, retaining their planar reexports, to preserve compilation-unit headroom.

Tree operations and vector growth may allocate; the logical budget is not an allocator bound. Publication, its audit and metric construction remain synchronous at replay finish. Initial solver queue construction remains synchronous, as do the other initial and replacement boundaries listed above. Remaining solver ownership, mappings and allocator release are not fully drained by this seam.

## Initial auditor preparation

Initial retained solver preparation now advances the existing independent auditor builder one logical unit between yield checks after preparing the world. Synchronous construction drains the same builder, preserving warm replay and solver encoding. Cancellation transfers the partial auditor builder to the existing preparation retirement owner, which drains its geometry before the world and compiled model. The real-engine fixture cancels at every initialization cut, observes actual partially built auditor geometry, and checks bounded retirement and batch encoding. The SQLite-backed geometry fixture, focused model/audit tests and all 14 session laws passed. The planar host test unit measured 3,989 of 4,000 active lines, with zero over-limit units.

Cloning the problem for the auditor, per-region/index construction inside auditor units, search initialization, warm placement geometry, the initial pending queue and publication remain synchronous. Logical retirement does not bound source-problem, allocator or other retained ownership release.

## Replacement auditor preparation

The retained replacement world stage now advances the independent auditor builder under the same logical budget before handing off to replay. The completed builder stays owned by the prepared replacement until application, so replay can construct its successor without rebuilding the auditor. Partial and completed builder geometry is retained and drained before the replacement world and model on cancellation or stale rejection. The existing session driver reports the added units and requires no interface change.

The real-crate fixture covers cancellation at every world and auditor preparation cut, verifies that partial auditor geometry is actually drained, checks budgets 1, 2 and 7 against batch encoding and subsequent solver steps, and confirms the old solver remains unchanged. The SQLite-backed geometry fixture, focused model/audit tests and all 14 session laws passed. The geometry-only guillotine rectangle split moved into the geometry crate to preserve source headroom; the engine limits check reported 3,987 of 4,000 planar host test lines, with zero over-limit units.

The auditor's problem clone, region/index construction inside individual units, search initialization and final publication remain synchronous. The budgets are logical counts and do not bound allocation or final owner release.

## Completed auditor retirement

Completed solver retirement now drains the pending queue, world and search entries, then cached auditor seats and auditor shapes and sheets, before model retirement. This applies to the partial successor returned on replay cancellation and to completed old solvers. The auditor's source problem and other solver ownership remain held by the wrapper until it is dropped.

The focused real-engine fixture checks the exact 17 logical units for an empty one-part solver against an independent SQLite count, verifies model retirement remains blocked until those units finish, exercises cached-seat retirement with a pinned placement, and retains replay parity and cancellation coverage. Focused model/audit tests and all 14 session laws passed. Data-only cut-plan and remnant types moved to geometry with planar reexports preserved; the engine limits check reported 3,986 of 4,000 planar host test lines, with zero over-limit units.

## Initial warm-replay cancellation

When initial preparation has already initialized a solver, its retirement owner now transfers that solver into the same completed-solver retirement path. Its budgets therefore cover queue, worlds, search and completed auditor geometry before model retirement. The real-engine fixture cancels after each fixed and free warm input cut, checks that the model remains blocked while geometry is present, and verifies bounded retirement and final batch parity. Focused model/audit tests and all 14 session laws passed; the planar host test unit measured 3,988 of 4,000 active lines.

The original warm iterator, buffered free rows, source problems, allocator storage and other solver ownership remain retained until their owners are dropped.

## Invalid warm-pose refusal

An invalid warm pose now returns the same `InvalidPose` refusal while keeping the initialized solver inside the terminal preparation. A subsequent advance remains terminal; the caller can transfer that preparation to the existing logical retirement owner. The retained 2D session now does so on preparation refusal and advances that owner through its existing retirement scheduler before reporting exhaustion.

The real-engine fixture checks exact refusal parity with the synchronous constructor, terminal subsequent advance, model-retirement blocking and bounded disposal. SQLite independently identifies the NaN coordinate as invalid. The real-session fixture checks the `invalid-pose` result, visible one-unit retirement progress, completion and preserved refusal; its document conversion is a focused stub. The complete session suite and 14 native planar laws passed. `repo limits` reported 3,990 of 4,000 planar host test lines, zero over-limit units.

The synchronous constructor still returns directly and disposes its local preparation on error. Warm iterator and free-row buffers, auditor source problems, allocations and other retained ownership remain outside the logical retirement counts. This change does not add a framework-wide custody guarantee.
