# Store replacement stall: worker admission stuck in the page reservation (2026-12-11)

## Result
The root cause is narrowed to one function but not fixed. No fix was made: every candidate file is on `fleet-convergence-overwrites.list` or needs a 3 h cascade rebuild (see Blockers). The journeys table is in the last section.

## What the stall is not
- Not a Web Worker, OPFS, COOP/COEP, SharedArrayBuffer or missing-bundle problem. `worker=None` in the trace means the logical `WorkerJobSession` of the store initializer, not a browser worker. Typed operations (`setActiveExample`) get their sessions from the same admission code within about 100 ms, and no request fails with 404.
- Not the window-tick latch and not a missing extension transport (earlier notes).

## Live reproduction
`g3d-probe.ts` with `PROBE_DIAG=1 PROBE_KEEP='g3d-probe admit|idle ceiling|document load stalled'`, after rebuilding generation3d, flow, math and brep with a temporary diagnostic in `drive_initializer`.
- The admission of the store initializer (`RefusedWorkerSource::admit_pending`, mounted phase `source`, then `authority`) advances 11 calls normally (n=0..10: binding, authority prepaid storage, fault page builder init, staged page write, commit).
- From call n=11 on, every call returns zero progress, forever (more than 227 000 calls over 30 s): `phases=("authority","source") moved=false delta=0 yield=false cancelled=false`, a 1 MiB copy / 16 MiB capacity grant and 40 to 60 items left per turn.
- `store_initializer_admission_phase_moved` never fires again, so `worker_idle_since_us` stays set and at 30 s real time `store_initializer_worker_idle_is_dead` faults with `store initializer worker admission made no progress within its idle ceiling; mounted phase authority, batch phase source`. The replacement then retires, queued `setActiveExample` and `setContributions` are rejected, the math extension never contributes, and Vector stays `Computing`.

## Where it stops
`OriginalWorkerJobAdmission::advance` (`🧰️framework/🔨️modules/🧵️job/👷️worker/🎟️authority/🚪️admission/🦀️.rs`) in the `authority` phase calls `OriginalWorkerPageReservation::admit_step` (`🧵️job/📬️outcome/👷️worker/🦀️.rs`, line 25). After the fault page is committed (n=10), the next sub-step is `builder.seal(cx)`, which is the step that returns `Progress(default)` with `work: 0` without error. The silent exits of that family are, in order: `cx.payload_page_granted()`, `cx.should_yield()`, `permits(cx, demand)` (`🧵️job/📬️outcome/📦️builder/🦀️.rs` lines 85 to 110, `⛽️staged/🦀️.rs` lines 38 and 50). The live values rule out `should_yield`, cancellation and the grant sizes, so the remaining suspect is `payload_page_granted`: it is reset only by `release_turn_reserve` and by creating a new `StepContext`, and the maintenance ladder's context for the document load may not be renewed between the commit (which sets it) and the seal. The unit test `idle_worker_waits_without_faulting...` hides this because it calls `testkit::renew_payload_page_grant` before every turn.
Sharper candidate after reading `admit_step` again (still unproven): once the fault page is sealed, `admit_step` takes its last branch (`else{return Ok(true)}`) and posts no receipt, and the caller `OriginalWorkerJobAdmission::advance` then does `self.prepared.admit_step(cx)?; return Ok(false)` as well. If `OriginalWorkerPageReservation::ready()` is false at that point (it also requires `binding.is_some()`, `origin.body_ready()` and `payload.len()==ORIGINAL_WORKER_FAULT.len()`), the admission repeats a call that neither advances nor posts progress, which is exactly the observed n=11.. loop with `delta=0`. Cheapest proof: one diagnostic line in `admit_step` printing the four `ready()` terms plus `has_pending_return()` at that branch.
- The files that hold this branch (`👷️worker/🦀️.rs`, `🚪️session-admission`, `🎟️authority/🚪️admission`) are on the overwrite list, so I did not edit them. The unlisted files (`⏱️context`, `📦️builder`, `⛽️staged`, the contract test directory) only matter for the page-grant hypothesis.

## Proposed fix (needs edits on listed files)
1. Failing law first: in `🔬️plugin-runtime-plugin-builder-contract-part-1-x/🏁️replacement-close-cancellation-and-nested-window/🦀️.rs`, drive the initializer admission through `app.maintenance_step` WITHOUT `renew_payload_page_grant` and assert the admission reaches `session.is_some()` within a bounded number of turns.
2. Fix in the owner of the turn context (ladder pass or `release_turn_reserve` call site): grant the page once per pass and clear it when the pass starts, instead of carrying it across turns.
3. Separately, `store_initializer_worker_idle_is_dead` should also be restarted by any non-default `admitted_delta`; today only a phase change restarts it, so a slow but progressing sub-phase is faulted too (the doc comment names only the slot scan as the non-progress case).

## Blockers
- Fleet convergence: the initializer file, the journey matrix, the vite builder, the window-tick latch and the cargo lock files are on `fleet-convergence-overwrites.list`, so I made no further edits to them. The temporary diagnostic in the initializer (the `g3d-probe admit` block after `let moved=...`) is an uncommitted edit that the rejoin will overwrite; it is gated on runtime diagnostics and can simply be dropped.
- Rebuild cost: any edit in the framework makes flow, 9 extensions, 2 playbooks and generation3d stale. Build times here: generation3d 22 min, flow 20 min, math 11 min, brep 11 min with the right grant.
- Build pitfalls found (kept in `g3d-comps.sh`): an outer `repo capacity run` with a grant smaller than the unit (1000 MB for the 4217 MB brep unit) makes the build wait for itself until the 90 min deadline; no outer wrapper works, the host warden did not cancel it.
- Bare-load extensions: the default document does request the math and brep manifests on a bare load (`dispatchActiveExample` via `useInitialExampleReadiness`), so that gap is not open; the nodes only stay unresolved because the stalled replacement blocks `setContributions`.

## Journey rows
Not live-checked: no node is `Evaluated` beyond the three literals, so the node name, panel layout, slider thumb and 7 Evaluated points of `📓️journey-matrix-limits.md` remain open.

## Journeys, en and de
See the table appended below by the final run.

### Table (last run, 2026-12-11, all components of the stall build)
| Journey | en | de |
|---|---|---|
| mount | pass | pass |
| examples | pass | pass |
| inspection | pass | pass |
| evaluate-mesh-workbench | fail (nodes stay Queued/Computing) | fail |
| evaluate-box-fillet | fail | fail |
| edit | fail (stops at the 7 Evaluated step) | fail |
| undo-redo | fail (same) | fail |
| export | fail | fail |

All five failures are the same stall. Note that the probe also showed unresolved node names (`Math.vector`, `Brep.curve.polygon`) in this build, so the extension components still loaded as stale or unregistered; the name pattern of the edit rows stays unchecked.

## Changed files
- Temporary diagnostic (listed on the overwrite list, will be dropped on rejoin): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🧰️store-replacement-initializer-and-retirement/🦀️.rs`
- Ticket scripts only otherwise: `g3d-probe.ts` (filter, per-5 s status, `PROBE_KEEP`), `g3d-comps.sh` (no outer capacity wrapper).


## Proven cause and fix (2026-12-11, later run)
- Law first: `worker_admission_reaches_its_session_without_a_renewed_page_grant` in `🔬️plugin-runtime-plugin-builder-contract-part-1-x/🏁️replacement-close-cancellation-and-nested-window/🦀️.rs` drives the real store-replacement admission through `maintenance_step` stage 14 without the test-only `renew_payload_page_grant`. Before the fix it stalls (`admission stalled at turn 75 in phases ("authority","source")`), exactly the live signature.
- One diagnostic line in `OriginalWorkerPageReservation::admit_step` proved the cause: every no-progress call showed `binding=true body_ready=true fault=true init=true pages=Some(0) staged=None published=None page_granted=true`, grant sizes ample, no yield, no cancel. The admission is parked on `begin_staged_page_funded`, which refuses while `payload_page_granted` is true, and nothing clears that flag for the owning pass. The earlier suspects (`ready()` terms, seal) were wrong: the fault page was never begun.
- Fix: new `StepContext::renew_payload_page_grant` (`⏱️context/🦀️.rs`); `maintenance_unit_step` (`🪜️maintenance-ladder/🦀️.rs`) calls it on entry, so each maintenance unit pass owns one fresh page step instead of inheriting a grant spent by an earlier phase or pass.
- Law after the fix: passes (1 passed). The temporary diagnostics (job worker file, store initializer) are removed.
- Listed files edited (recorded in `fleet-convergence-post-backup-edits.list`): `📬️outcome/👷️worker/🦀️.rs` (diagnostic added and removed again, net unchanged), the store initializer (diagnostic removed), `🪜️maintenance-ladder/🦀️.rs`.
- Host notes: the rust image filled twice (freed old `components/runs/*/w` and a lane `incremental` dir); the memory-growth gate for the 2.1 to 3.1 GB plugin test units needs about 7.9 GB available, so cargo attempts were retried by `🐚️cargo-retry-capacity.sh`. The wider regression run of `plugin_builder_contract_tests_1` was not completed.

## Status at 13:50 (journeys not yet re-run)
- Rebuilt with the fix: flow (rc=0 12:10) and math (rc=0 12:30). brep, generation3d, prepare and activate are queued: `g3d-rebuild-rest.sh` has waited for its 3000 MB capacity grant since 12:51 (head of the queue, spare 0.8 to 1.4 GB) while a peer process (pid 2653, mcp staging build plus a stream of cargo-growth requests) keeps taking the memory. Driver stages need an admitted grant: unadmitted they are cancelled by the host warden at about 2 GB.
- Resume: `sh g3d-rebuild-rest.sh` (brep then `g3d-chain.sh component`), then `sh g3d-serve.sh &`, then `sh g3d-journey.sh <dir>` for the 8 journey directories in the order of `📓️native-serve-journeys.md`, then check edit/undo-redo node names live.
- Final 8x2 table: not available yet (no journey was run against the fixed build).
- Wider regression run of `plugin_builder_contract_tests_1`: not done (needs about 3.1 GB growth grant, same starvation).
