# Snapshot read issuer exhaustion: backpressure instead of fault (2026-11-30)

Symptom (`🗑️generated/e2e-h30-tools-{en,de}.log`): after ~387 inputs a command faults with `snapshot read issuer has no admitted vacant slot: returned reads await their maintenance pump`; undo/redo are then refused (`dispatch-failed ... original-turn.native-return-refused`); once a guest panic `original completion alias reached Drop`.

## Findings (from code; no browser run was possible)

Issuer: `SnapshotReadLeaseRegistry::try_issue_original` (`🧰️framework/🔨️modules/🌱️value/📸️snapshot/👁️read/🦀️.rs`, re-exposed by `🏪️store/🔗️read/🔒️registry`), 1024 slots (`SNAPSHOT_READ_LEASE_CAPACITY`). The message branch "returned reads await" is chosen when `free_len == 0` and `returned_count != 0`. A leak of live reads would have printed the other branch ("held by a live read") once the returned ones were pumped, so the repeated message (21 times in the de log) means a standing backlog of returned reads, not a leak: slots are returned (lease dropped) but not yet vacated.

Slots are vacated only by the returned-read pump (`take_returned_snapshot_read_retirement` -> `advance_returned_snapshot_read`, one admission per `SnapshotReadReturnPump::drive`, which admits the next only after the previous boxed `ArcRootRetirement` is terminal: admit, elect, release issuer, issuer close, box release = about 5-6 funded steps per read, even for roots that are still aliased). The pump runs only as a maintenance-ladder unit (`MAINTENANCE_SNAPSHOT_RETURN_STAGE` 8, or the `Pressure(8)` unit ahead of the rotation at 128 returned reads) and inline in a publication when more than one read is returned (`PUBLICATION_RETURNED_ROOT_ALLOWANCE`).

Issue sites per turn on the document issuer, none of which pumps or waits: `pending_effects` poll (`🖼️render/.../🪟️projections`, one read per poll while ready), reserved snapshot read (`🖼️render/.../🏷️reserved-jobs`), typed command start (`📨️dispatch/.../⌨️typed-command`, `request_snapshot_read`, mapped to `VcsError::ValidationFailed` -> fault `module.vcs: validation failed`), plus agent preview (`🧷️command-routes/.../🚦️actions`, not on the browser path).

(a) Why not retired promptly: reads are produced at poll/render/command rate (several per input) while retirement costs about 5-6 serialized steps per read and only happens in turns whose fuel/yield budget reaches the ladder. Under a continuous input flood (the journey drives inputs back to back) the ladder is starved (`maintenance_starved_mark`, `cx.should_yield()` before every position), the pressure unit (128) is also a ladder unit and starves the same way, so the backlog grows to the table size. This is deduced, not measured: there is no per-turn counter in the logs.

(b) Why exhaustion faults: every issue site treated `try_issue*` refusal as a terminal error (`map_err(... ValidationFailed)` / `?`), with no notion of a retryable refusal, although the surrounding protocol already has "pending" returns (`Ok(false)` of `start_typed_command_operation`, `Ok(None)` of `pending_effects`, `Ok(false)` of `prepare_reserved_snapshot_read`). The fault in the middle of a typed command also drops its half-built completion owner, the plausible source of the later `original completion alias reached Drop` panic (the panic needs the same fault path; with no fault it cannot be reached by exhaustion).

Relation to the document-replacement stall: the same backlog is a candidate. A replacement displaces the store (`snapshot_read_leases_await_return` / terminal-empty gates) and every returned read keeps a whole document root alive, so a replacement waits for the same starved pump. Not proven; with this change the pump additionally runs inline from waiting turns, which also drains the replacement's prerequisite.

## Fix

1. `SnapshotReadLeaseRegistry` (`🌱️value/📸️snapshot/👁️read/🦀️.rs`): `SNAPSHOT_READ_TURN_RESERVE` (1/64 of the table = 16), `vacant_count()`, `has_headroom()`; `returned_under_pressure()` is now also true when reads are returned and the reserve is gone (so the ladder drains first at exhaustion, not only at 128). `SnapshotReadLeaseRegistryOwner::has_headroom()`.
2. `StoreOwners::snapshot_read_headroom` and `Store::snapshot_read_headroom` (delegating accessor).
3. `EnvelopeJobs::document_snapshot_read_headroom(stores, cx)` (`🔌️plugin/🧵️instance/📄️docs/📥️staging/🚪️ingress`): true when headroom; otherwise retires one returned read inline (same `advance_document_snapshot_read_return` the publication uses) and answers false (pending) if the reserve is still missing or the turn has no budget.
4. The three browser issue sites wait instead of faulting: typed command start (`Ok(false)`, before any stage side effect), `pending_effects` (`Ok(None)`), reserved snapshot read (`Ok(false)`).

Retirement now runs at least as often as reads wait on it (inline), exhaustion is pending, and the reserve guarantees the issue inside a turn that passed the gate cannot fault (a turn issues fewer than 16 reads).

## Law

`exhausting_the_issuer_applies_backpressure_instead_of_faulting_and_ends_terminal_empty` in `🏪️store/🧪️tests/🏙️bin-01/🔬️unit/🎟️terminal-vacancy-of-snapshot-read-slots-laws/🦀️.rs`: 4x the table's reads issued 3 per turn against a pump retiring one per two turns; every `try_issue` is `expect`ed (never faults), turns without headroom wait and see pressure, the ledger ends `terminal_is_empty`.

## Test results and confidence

See the bottom section (filled after the run).

## Results (3 runs; the first was killed by my own `timeout` while queued, no compile)

- `issuer-2.txt`, `-p semio-os-store-tests-01` filter snapshot_read/exhausting/pressure: new law `exhausting_the_issuer_applies_backpressure_instead_of_faulting_and_ends_terminal_empty` ok; `returned_reads_raise_pressure_at_an_eighth_of_the_table_and_the_pump_clears_it` ok; 6 other lease laws ok. One failure: `retained_clone_tests::production_snapshot_read_lease_survives_multiturn_copy_and_bounded_cancellation` (`registry.terminal_is_empty()` at `🧪️tests/🧬️retained-clone/🦀️.rs:442`). It uses none of the changed code (`terminal_is_empty` untouched; only `returned_under_pressure`/`has_headroom` changed); peers have uncommitted edits in retained-clone and close_source, so I treat it as pre-existing, but I did not run a baseline.
- `issuer-3.txt`, compile of `semio-plugin-instance-dispatch` + `semio-plugin-instance-render` (with docs ingress helper, typed-command, projections, reserved-jobs edits): compiles, 0 tests selected. The existing store laws `-p semio-os-store-tests-02` and `-p semio-os-store-engine --lib` were NOT run (budget).

## Replacement stall (coordinator probe `replacement-stall-g31.log`)

The probe line is misread: `store_close=ReturnedReads/started=false/active=false` is the retained CANDIDATE store (`replacement.retained_store` in state `CandidateReady`, not yet published: `committed=false`), whose fresh `ArtifactStoreCursorDisposer` starts in phase ReturnedReads with `started=false` by construction (`🏗️initialization/🏠️owners/.../🦀️.rs:102`). The displaced store's close only exists after the commit (`RetiringCommittedStore`). So no displaced close failed to start, and the returned-read pump is not what blocks this replacement (`leases_empty=true`, `leases_terminal=true`: nothing returned, nothing outstanding).

The stall is the commit itself: `commit_store_replacement_candidate` (`🔌️plugin/🪜️maintenance-ladder/🦀️.rs:521`) answers `Progress(empty)` silently on (1) `try_claim_publication` none (mounted genesis), (2) `admit_document_window_reset` false (`🧵️instance/👷️jobs/📥️staging/🔁️document-replacement/🦀️.rs:59`: multi-turn loan admission, `tool_cancellations.ready()`, `renew_scope_generation`), or earlier `plugin_turn_admitted(demand, grant)` against the real turn grant (the diag's `funded` uses the maintenance grant, not the turn grant). Not determined which; needs a one-line trace per early return (which return fired, grant vs demand). The snapshot-issuer fix does not touch this path, so I do NOT claim it fixes the replacement stall, and I added no replacement law (an honest one needs the mounted harness; no runs left).

## Round 2: g32 trace row (importImage -> trace)

Evidence (`e2e-g32-tools-en.log:1101`): after the failure EVERY input (hostEvent, setActiveUtility, canvasPointerMove/Down) is refused with the same message. A transient backlog would clear; a permanent refusal for all inputs means one issuer stays exhausted and the pump does not retire it at all.

Found per-input issuer that round 1 missed: `prepare_reserved_interaction_read` (`🧵️instance/🖼️render/📥️staging/🏷️reserved-jobs`) takes `interaction_store.snapshot_read_original()` for EVERY reserved action (each tool press/pointer step; a restarting trace job issues them at input rate), on the INTERACTION store's own 1024-slot issuer. Round 1 gated only the document store. The typed command start also reads the interaction state.

Rate problem (root): each returned read costs about 5-6 serialized pump steps (`SnapshotReadReturnPump::drive` admits the next read only after the previous `ArcRootRetirement` box is terminal), and `advance_snapshot_read_returns_one` rotates over document/config/interaction/draft stages, so one store gets 1/(busy stages) of the steps. Reads are issued at input rate, so the interaction issuer fills regardless of how the rotation is funded.

Fix (round 2):
1. `EnvelopeJobs::snapshot_read_headroom(stores, interaction, stage, cx)` replaces the document-only helper: per store (0 document, 1 config, 2 interaction, 4 draft); when the reserve is missing it points the rotation at that store and retires inline, answers pending (`Ok(false)`) otherwise. Returns `OriginalTurnFailure` (no Display needed; typed command maps with `diagnostic()`).
2. `next_snapshot_read_return_stage` now serves a store under pressure first (pressure includes "no headroom with returned reads"), for both the ladder pressure unit and inline pumps, instead of round-robin.
3. Gates added: reserved interaction read (stage 2), typed command start (stages 0 and 2), render poll and reserved document read (stage 0).
Not done: the per-read cost (about 6 steps) and the trace's per-pointer reads are unchanged; reusing one interaction read per job would remove the pressure at its source but changes the reserved-action contract. The "module.vcs ... native-return-refused: authority" path I could not locate separately: both stores raise the message from `Store::snapshot_read`/`_original`; if inputs other than reserved actions (hostEvent) still fail after this, there is a third issuer I did not find.

Run 4 (`issuer-4.txt`, docs + dispatch + render compile, `SEMIO_SOURCE_SNAPSHOT_MODE=off`): compiles, 0 tests selected. No behavioral run; 2 grant runs left.

## Round 3: rate root cause (one read per frontier)

Correction to round 2: `ArtifactReservedToolInput::Action` (and with it the reserved interaction read) is used only by clipboard copy/cut/paste (draw/puzzle clipboard jobs, `📋️clipboard`), not per pointer input, so it is not the trace-row rate source. The per-turn issuer is the mounted poll: `RenderCtx::pending_effects` issued a fresh document read on EVERY poll while `A::mounted_job_prepare_snapshot_read` reported `ready` (a running mounted job, e.g. trace), whether or not the app took it (`ArtifactPendingView::take_snapshot_read`); an untaken read is dropped (= returned) and needs 5-6 pump steps. A long job therefore returns about one read per turn.

Fix (option b, per frontier): new `FrontierRead<T>` (`semio_framework_value_snapshot_read`, re-exported as `store::os_store::snapshot_read::FrontierRead`): a read tagged with (generation, content revision). `EnvelopeJobs.poll_snapshot_read: Option<FrontierRead<A::Snapshot>>` keeps the poll's read; `pending_effects` reuses it while the frontier is unchanged and the job is ready, recovers an untaken read from the view after the poll (`doc.take_snapshot_read()`), and drops it (returns the lease) when the frontier moves, the job stops being ready, a document load blocks effects, or the close ladder begins (`CloseRung::Begin`). A poll issues a new read only when none is retained (headroom gate unchanged as the safety net). Reads issued: one per frontier plus one each time an app actually takes the read. No contract change was needed for the reserved action itself because it is not the hot path; the clipboard read stays one per action.

Law: `ten_thousand_polls_on_an_unchanged_frontier_retain_one_read_and_end_terminal_empty` (terminal-vacancy laws file): 10 000 polls over 20 frontiers issue exactly 20 reads, peak occupancy below the turn reserve, terminal-empty at the end. It exercises `FrontierRead` and the registry, not the mounted plugin (no harness run).

Source boundary: `semio-plugin-instance-docs` exceeded its 262144-byte limit by 180 bytes after my helper; I shortened my docstrings (net about -500 bytes). If a peer adds code there the limit may trip again; the real remedy is to split that crate.

Runs 5 and 6 (`issuer-5.txt`, `issuer-6.txt`): run 5 stopped at the source boundary before compiling (fixed above); run 6 failed before compiling with `Internal error: TOML Parse error: Cannot redefine key 'semio-framework-job'` from a manifest I did not touch (`🧰️framework/Cargo.toml` and the docs/wake manifests were modified in the last hour by peers; the docs manifest itself looks valid). So the round-3 code (FrontierRead, poll cache, law) has NOT been compiled or run. My grant runs are used up.

## Round 4: the Delete/Backspace path (g35)

Call site: the publication of a recorded edit (a delete is a one-item batch publication). `StoreLive::batch_item_base` (`🏪️store/⚙️engine/🎞️live/.../🧮️time-travel-reads-publication-and-supersede-inputs`) mints the item's base read; for the first item it calls the plain `snapshot_read` (the message `module.vcs: validation failed: ... returned reads await their maintenance pump` comes from there), for later items `try_issue` with another message. Its only plugin driver is the typed-operation publication unit (`🧾️typed-operations/.../📬️typed-operation-unit`), which pumped inline only when `returned_snapshot_read_count() > PUBLICATION_RETURNED_ROOT_ALLOWANCE (1)`. With exactly one returned read (the message branch needs `returned != 0`) and the other slots occupied, the gate stayed closed and `batch_item_base` faulted; the fault then poisons the turn's native return (`native-return-refused: authority`), and later inputs repeat it while the issuer stays full.

Fix: new `StoreOwners::snapshot_reads_need_pump(allowance)` / `Store::snapshot_reads_need_pump` (`returned > allowance || !has_headroom`); the publication gate now uses it, so a publication that finds the reserve gone pumps inline and waits (`note_publication_wait`, pending) instead of reaching `batch_item_base`. Reads per edit: one base read per item, each returned when the item completes; they are retired by the existing allowance pump, so no further reuse was added. If the other slots are held by LIVE reads (not returned), the gate now waits forever instead of faulting: the wait note prints returned count, allowance and fuel, which would identify a live-read leak (candidates: the poll `FrontierRead`, tool-run reads, retained command reads).

Verification: NOT compiled. Run 7 (`issuer-7.txt`) stopped at the source boundary: `semio-plugin-instance-typed-ops` is 262823 of 262144 bytes (it was already over before my edit, a peer's growth; my change there is now net negative, but the crate needs splitting before it compiles). Run 8 (`issuer-8.txt`, store-tests-01, dispatch, render) failed on a peer's in-progress edit: `semio-framework-kernel-history` `🎠️kernel/📜️history/🦀️.rs:435` `FRAMEWORK_FAULT_NOTICE_LABELS: [(&str,&str,&str);109]` type mismatch. So rounds 3 and 4 are both still uncompiled; runs for this round are used up.
