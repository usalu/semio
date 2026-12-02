# 3D House switch stall (10:37 wasm) - interim findings (agent `house`)

## Reading of the evidence
- `🗑️generated/matrix-v3/3d/results.jsonl` (10:37 run): `act.setActiveExample` baseline Demo "effect" after 8 s, House `execute 439820 ms` no effect, then every later row sees `counts null`. The `zero-progress ... elapsed 438100us, ceiling 8000us` fatal is logged at row `io.import-archive` (about 1500 s later), NOT during the House switch. `elapsed` is a measured wall stall of a 64-turn funded-fruitless close run, so it is 0.44 s of wall time; it is a separate event and not the 440 s (coincidence of numbers). So there is no single 440 ms non-yielding turn to slice.
- The classifier fix (count-only verdict, `wall-clock-zero-progress.md`) is already in the 10:37 build; the fault there is a second symptom, not the cause.

## Browser reproduction (current server on 3D 6087, same wasm family, probe `matrix-v3/house-switch-probe.mjs`)
- Fresh boot -> House: applied in 13 s, back to Demo 2 s (p3). Demo -> House -> Demo (no edit): 18 s / 5 s (p4, p7). No stall.
- Boot -> `addNodalLoad` (command with args) -> Demo -> House: REPRODUCED (p5, p6, matrix `--only act.addNodalLoad,act.addMemberUdl,act.setActiveExample` m2: House `no effect before timeout`). The replacement load of the Demo command (issued right after the edit) never commits; console after 120 s: `plugin.document-load.failed ... document archive load made no progress for 120000400us ... phase=AwaitReplacement stage=5 members_done=0 state=Running` (stage 5 = `CandidateReady`: the commit step of the store replacement never runs / never completes). The House command queues behind it. The harness Demo "effect" check is vacuous (an `addNodalLoad` changes no entity counts), so the stall begins at the Demo replacement after an edit, and House only inherits it. Also: guest trace `typed-operation slots live=3/64 peak=3` appears at that Demo command (after an edit), never in the no-edit runs.
- Cumulative edits in the full matrix are therefore the trigger; a fresh House switch is healthy (16 s as measured on 21:27).

## Suspects in the commit path (`🪜️maintenance-ladder` `commit_store_replacement_candidate`)
- `mounted_genesis` branch: `lease.try_claim_publication()` returning `None` returns an EMPTY progress forever (no refusal, no wait classification). It fails when any of the three claims (app scope, keyed document claim, operation claim) is held or has the cancelled/finished bit, and only cancelled/finished(operation) are pre-checked, not the document claim's finished bit or a permit held by a lingering edit operation.
- `admit_document_window_reset` false is the same silent empty progress.
Neither is confirmed yet.

## Native laws (private `C:\t\house`, build dir `C:/t/house/b`)
- `fem3d_replacement_after_an_edit_reaches_ready_without_help` (new, `✏️editor/🧪️tests/🔁️live-cleanup`): archive-load replacement after one `AddNode` edit: PASS (2 passed with the existing lease law, 8 s). So the plain archive path is not the trigger.
- `fem3d_example_switch_after_an_edit_settles_for_demo_then_house` (new, same file): typed `SetActiveExample` Demo then House after an `AddNode` edit with the live pump; PASS (3.4 s): typed Demo then House after an edit settle natively. The native fixture does not reproduce the browser stall, so the trigger is host-only (keyed publication leases of a command with args, or host turn grants), not the replacement ladder itself.

## Status
No Rust fix yet. If the typed-command law fails natively, the fix goes into the mounted-genesis claim wait (turn the silent `None` into a classified wait and release/finish the document claim of the displaced edit operation). If it passes, the trigger needs the real keyed lease of an `addNodalLoad` with args (command-with-args path, same as cmdact's timeouts) and the next step is a trace of `try_claim_publication` in the browser.

## Next step for whoever continues
Add a one-line trace in `commit_store_replacement_candidate` for the silent `try_claim_publication() == None` and `admit_document_window_reset == false` returns (name which of the three claims failed) and republish; the browser repro is `node matrix-v3/house-switch-probe.mjs <out> 150000 Demo,House` with `EDITS=1` (about 2.5 min, dumps console every 10 s). Overlaps with cmdact (act.* with args timing out at 75 s in the 10:37 run: same edit-then-queue shape). Changed: new laws only (`live-cleanup/🦀️.rs`), probe `matrix-v3/house-switch-probe.mjs`.

NOT READY: browser repro exists (edit via command, then Demo/House replacement never leaves CandidateReady), native laws do not reproduce it, no Rust fix made


## 2026-11-29 night: agent `replace` (typed waits, blocker analysis; native run not finished)

### Reading result (no browser blocker named yet)
`commit_store_replacement_candidate` (`maintenance-ladder/🦀️.rs`) has exactly two silent non-progress returns, and the 3D stall at `CandidateReady` (stage 5) must be one of them (the stage-14 reading is already turned into `AwaitingInput` by the ladder, which is why only the 120 s load fault ever surfaced):
1. `mounted_genesis` branch: `lease.try_claim_publication() == None`. `PublicationClaim::try_claim` is `compare_exchange(0,1)`: it fails when the claim is held, but ALSO when the cancelled (2) or finished (4) bit is set. The old pre-check covered only cancelled on all three claims and finished on the operation claim, so a finished app-scope or document claim wedged silently.
2. Archive-load path (no genesis, the example-switch load): `admit_document_window_reset` returns false until `ToolCancellationIssuer::renew_scope_generation_once` swaps the app scope. That renewal waits (returns `Ok(false)`, no counter, no typed state) while ANY tool lease is alive: `Arc::strong_count(state) != 1`, or any occupied operation/document slot. Stage 18 cleanup waits on the same custody. So one lingering lease (the browser shows `typed-operation slots live=3/64` only after an edit; native laws settle every typed operation first) holds the replacement forever. This is my best (unconfirmed) candidate for the browser stall. The visual/results job is NOT a tool lease (`root_cancel_token`, `mounted-state`), so it is ruled out for this path.

### Changes (all unverified by a build, see status)
- `🔌️plugin/♻️cancellation/🦀️.rs`: `ToolCancellationLease::publication_is_closed()` (cancelled or finished on app, document and operation claims) and `publication_claim_holder()` (names the held claim).
- `🔌️plugin/♻️cancellation/🎟️issuer/🦀️.rs`: `ToolCancellationIssuer::renewal_blocker()` (names the live alias or occupied registry that keeps renewal from starting).
- `🔌️plugin/🪜️maintenance-ladder/🦀️.rs`: the pre-check refuses (typed `Cancelled`) on any closed claim; a held claim and a refused window admission now record `MaintenanceCursors.replacement_wait` (new field, `📥️staging/🧱️components/🦀️.rs`); `expire_stalled_document_archive_loads` appends `waiting_on=<reason>` to the `plugin.document-load.failed` fault. The return stays an empty `Progress` on purpose: the ladder maps it to a classified wait AND drives the 120 s deadline (returning `AwaitingInput` directly would skip `archive_wait.observe`).
- New laws (both twins): `fem3d_replacement_while_the_edit_operation_is_unsettled_reaches_ready` and `fem2d_...` (edit dispatched, NOT settled, then the replacement load; a failure prints the final load status incl. the new `waiting_on`).

### What the coordinator should do next
The next published wasm prints the blocker in the console fault of the 3D repro (`EDITS=1 node matrix-v3/house-switch-probe.mjs <out> 150000 Demo,House`): look for `waiting_on=`. Expected values: `a live tool lease still aliases the cancellation registry` or `a live tool operation still occupies the cancellation registry` (renewal blocked by a lingering edit lease; fix then goes into who retains the edit operation's lease: typed-operation retirement, stage 16/18), or one of the `... publication claim ...` strings.

### Status
Native build `C:\t\replace` (+`replaceb`), launcher `🗑️generated/replace/run.sh editor_live_cleanup fem3d_replacement`, log `🗑️generated/replace/log1.txt`: the machine is saturated with other agents' cargo jobs, 46 crates compiled in about 1.7 h and the test crate is far from built, so NO law has run and the edits have not been compiled. The build was left running (not killed); `C:\t\replace*` must be deleted by whoever finishes or abandons it.

NOT READY: no root-cause fix; typed wait/refusal classification written but not compiled or run (build starved by host load)

### Update (same night)
The first native build died at `semio-os-dsl` with os error 206 (command line too long) using a separate build dir `C:\t\replaceb` (deleted). Relaunched with build dir = target dir `C:\t\replace` (as the `lc` agent did), log `🗑️generated/replace/log2.txt`. Still no law has run; status unchanged: NOT READY.

### 2026-11-30 native result (agent `replace`)
- Build works now (`C:\t\replace` for target and build dir; peers' transient breakage retried by `🗑️generated/replace/loop.sh`).
- `fem3d_replacement_revokes_the_read_leases_of_the_displaced_store` ok, `fem3d_replacement_after_an_edit_reaches_ready_without_help` ok.
- NEW `fem3d_replacement_while_the_edit_operation_is_unsettled_reaches_ready` FAILS natively: edit dispatched but not settled, then an archive replacement load never reaches Ready (status `Running`, completed 1106 of 1109, after 8000 pumped turns). This reproduces a replacement stall without any browser host.
- SpawnJob caveat (coordinator note): the law now prints the edit's `requested_effects`: it is `[]` (AddNode requests no SpawnJob), so no undriven job holds a cancellation alias here. The stall is real, not a helper artifact.
- `MaintenanceCursors.replacement_wait` stayed `None`: the commit step's two silent returns were never hit, so the native stall is BEFORE the commit (load member phase, 1106/1109), not at CandidateReady. The browser's stage 5 may be a second symptom or the same wait seen later; not yet reconciled.
- Next: the law now also prints `PluginApp::document_load_diagnostic` (phase, replacement state, `window_reset_wait`, holders); rerun in progress (`log-try*.txt`).
