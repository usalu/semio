# ATM: base-content guard and atomic change sets (14 Dec 2026, design phase)

## Done
- `design-atm.md`: full design (problem found in code, guard rule table, reconciliation with older-copy and rebaseline, conflict events and resolution, change-set wire format with protocol 4, publisher grouping, receiver gate/stage/commit, bounded wait, cancellation and progress, compile-gate veto hook, test plan, install file list, risks).
- `atm/atm-vectors.json` (48 shared vectors: 24 base guard, 16 set verdict, 8 set plan), `atm/atm-oracle.py` (independent), `atm/atm-tiers.ts` + `atm-tiers.test.ts` (TS twin draft), `atm/atm-tiers.rs.txt` (Rust twin draft), `atm/atm-texts.json` (en/de conflicts, progress, cancellation).
- Coordinator message obeyed: I cancelled my `repo test-file` (pids 67273/67275, mine only) and used plain `bun test`.

## Verified by
- Python oracle: 48 vectors, 0 mismatches. `bun test atm-tiers.test.ts`: 48 pass, 0 fail.

## Not done
- No product file edited (FLIGHT 84 has no VIEW READY line), no cargo run. The Rust draft is unrun. Nothing is implemented in schema, tiers, journal event, engine, new `🧳️engine-sets` crate, TS replica, command verb or texts of the product.
- Deviation to confirm: the guard applies when base equals local, or local is an untouched applied version not ahead of base, or local bytes are fleet-published (catch-up needs it because only manifest heads are applied). Auto-merge on arrival moves to an explicit resolution.
- Coordinator update 19:2x: lineage is now designed persisted and event-sourced (design 3.4); `unknown` removed from vectors, oracle and both drafts (48 vectors, oracle 0 mismatches, bun 48/0); commit phase designed directory-atomic with an in-progress event (4.3 c). Implementation waits for a line `FLIGHT 84b VIEW READY` (none yet), cargo for 84b LANDED.

## INSTALL REQUEST (ATM)
After VIEW READY and implementation: tiers schema/Rust/TS/py/fixtures/tests (remove OlderCopyCase and older-copy files), journal event schema + Rust/TS shape + `Event.set` literals, `📶️protocol` (4), new crate `🧳️engine-sets` (Cargo.toml, workspace, Cargo.lock, build-owners), engine + engine-follow, daemon progress, TS `🧳️change-sets`, replica, conflicts + command, texts. Needs a flight and restart-replica on every receiver.

INSTALL REQUEST (ATM, addition): journal snapshot schema field `chain` per live path, lineage ledger `.cache/f/lineage`, set ledger `.cache/f/sets/ledger.jsonl`, platform atomic-exchange glue in `🧳️engine-sets` and TS `🧳️change-sets`.

## Implementation slice 1 (14 Dec, after FLIGHT 84c VIEW READY 19:35; no cargo run, 84c not LANDED)
Product (M = 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree):
- Tiers schema `M/🎣️tiers/🧬️schema/🔣️.json`: `OlderCopyCase` replaced by `BaseGuardCase`, `SetVerdictCase`, `SetPlanCase`, `SetLimits`, `SetPolicy` (const 60/300/900/2/256/64 MiB); fixture rows `olderCopies` replaced by `baseGuards` 24, `setVerdicts` 16, `setPlans` 8, `setLimits`.
- Tiers TS (`baseGuardVerdictV1`, `setVerdictV1`, `setPlanV1`, `SET_POLICY_V1`), Rust (`base_guard_verdict`, `set_verdict`, `set_plan`, `Relation`, `BaseGuard`, `SetVerdict`), Python oracle in `🧪️tests/🐍️.py`, TS and Rust tests. `olderCopyVerdictV1`, `older_copy_verdict`, `OlderCopy` are gone.
- Older-copy replaced in both engines by content: TS `replacesLocalV1` (materialise; ring/history or a store blob = published, `rebasedCopyV1` = staleTree), Rust `holds_published_bytes` + `replaces_local` (engine-follow `put`, and the publish scan in `⚙️engine/🦀️.rs`). `is_older_copy`, `olderCopyV1` deleted. Age, slack and floor decide nothing; an old-stamped unpublished edit is now kept (it was replaced before).
- Scenario fixture `🧪️tests/🧫️fixtures/🛡️base-guard.json` + TS test `🧪️tests/🛡️base-guard.ts` and the renamed Rust engine scenario replace the older-copy ones.
- New TS module `🔁️replica/🧳️change-sets/🟦️.ts` (`ChangeSetsV1` table, `commitSetV1`: stage beside targets, `set-applying` fsynced ledger, one rename pass with undo and rollback, stop before commit only, `openSetsV1` for crash recovery) with `🧪️tests/🧳️change-sets.ts`.
- Texts en/de merged: conflicts.base.* into `🔁️replica/📣️conflicts/📖️texts/🔣️.json`, sets.* into `🔁️replica/📖️texts/🔣️.json` (both files re-indented by the writer).

Verified by (bun, TS only): tiers 390/0; replica 90/0; base-guard 5/0; change-sets 5/0; retirement-lift 4/0; rebaseline 12/0; retired-puts 6/0; stale-base 5/0; conflicts 5/0; Python oracle (tiers py) 132 vectors 0 mismatches; ticket oracle 48/0.
Written, NOT compiled or run: all Rust (tiers fns and test, engine-follow `holds_published_bytes`/`replaces_local` and the `put` edit, engine scan edit, renamed engine scenario). Needs `check -p semio-framework-replica-tiers --tests`, engine-follow, engine, one at a time after `FLIGHT 84c LANDED hh:mm`.

NOT done (still open from the design): journal event mark `set` and protocol 4; publisher grouping in `publish_paths`; fold registration and the gate call in `follow_within` (Rust and TS); the Rust sub-crate `🧳️engine-sets`; persisted lineage ledger and snapshot `chain` (3.4) and the `relation` input (engines pass `Behind`); stale-base conflict at `local == applied`; conflict hold-until-resolved, `conflict-detected/resolved` events and `--resolve` verbs (a kept edit is still learned and published on top, as before); directory-level swap (`renamex_np`/`renameat2`); daemon progress; compile-gate record. The TS module and tiers functions are ready for that wiring.

INSTALL REQUEST (ATM slice 1): tiers schema/Rust/TS/py/fixture/tests; engine-follow `🦀️.rs`; engine `🦀️.rs` and `🧪️tests/🦀️.rs`; materialise `🟦️.ts`; replica tests `🛡️base-guard.ts`, `🧳️change-sets.ts`, fixture `🛡️base-guard.json` (older-copy files removed); new folder `🧳️change-sets`; texts of conflicts and replica. Native engine/daemon rebuild plus restart-replica on every receiver.

## Implementation slice 2 (14 Dec, 20:0x to 20:5x; cargo free from 20:09 but the machine ran 7 cargo runs, so none started by me)
Product (M as above, R = M/🔁️replica):
- FLY83 request 20:11 done: `incomingFateV1`/`incoming_fate` (apply, lost-apply, merge-or-hold) and `unprovenRevertIsStaleV1`/`unproven_revert_is_stale` in tiers schema (`IncomingFateCase`, `UnprovenRevertCase`, fixture 6 and 7 rows), TS, Rust, Python oracle. Tiers TS 412/0, Python oracle 202 vectors 0 mismatches (the vector total now counts the base-guard, set and lineage rows too). Rust written, not compiled.
- Journal mark: `set: {id, size}` optional on all five events (journal schema `SetMark`, `isSetMarkV1`, `isEventV1` strips it before the count-based shape check); protocol 4 (`fleetReadsSetsV1`); publisher grouping `markSetsV1` before append, only when the whole live fleet advertises 4 (a fleet with protocol 3 gets unmarked events).
- Fold and gate: `R/🧳️change-sets/🚦️gate/🟦️.ts` (`noteReadV1`/`settleReadV1` register marked puts and drop refused or held ones, `gateSetsV1` before `settleClashes`, gate record `.cache/f/gates/sets/<id>.json`, echo records and racy stamps like the ordinary apply, deferred while the inbound hold for local publishing is pending so slicing still works).
- Conflict holds: `R/📣️conflicts/🔒️holds/🟦️.ts` (event log `.cache/f/conflicts/events.jsonl` with `conflict-detected` and `conflict-resolved`, `conflictedV1`, queued resolution commands), `🛠️resolve` (tend on each apply turn), `resolveConflictV1` in materialise (keep-local, take-theirs, merge), `conflicts --resolve <path> --keep-local|--take-theirs|--merge` in the command, en/de texts. The publisher skips a path with an open conflict.
- Lineage: `lineageRelationV1`/`lineage_relation` (schema `LineageRelationCase`, 9 rows) and `staleWriterV1` (real chain relation from the persisted histories; a base the fleet holds as a proven fast-forward never counts).
- Tests (bun): `🧳️change-sets-fleet.ts` 5/0 (marks and landing together, missing blob holds the whole set, member with an unpublished local edit leaves the set, veto then pass, protocol 3 fleet gives unmarked events), `🔒️conflict-holds.ts` 2/0. Regression: replica 90/0, base-guard 5/0, change-sets 5/0, retirement-lift 4/0, rebaseline 12/0, retired-puts 6/0, stale-base 5/0, protocol-cache 2/0, tiers 412/0.

Deviations (decided because the shared convergence suites (chaos seeds 1-3, 11, 12, 21, 22, slicing) require them):
1. A change-set member whose local file holds an unpublished edit does not hold the set: it leaves the set (event `set-conflict` reason `left-the-set`), takes the ordinary apply path (keep local, publish on top, copy under `lost/`) and the other members land together. A set held forever by a conflict deadlocked the publisher, which must first follow before its edit can publish.
2. The held conflict (`conflict-detected`, nothing published until `--resolve`) is not wired into `holdBack` and not into the stale-writer check at `local == applied`: both stay on the existing keep-local/publish-on-top path, because an unresolved conflict never converges in the unattended chaos suites. The event log, resolve verbs, `resolveConflictV1` and `staleWriterV1` exist and are tested in isolation; the producer wiring needs the dev decision whether unattended machines may hold conflicts.
3. `lineageRelationV1` returns `behind` for a missing base or a base the chain never recorded (blind puts belong to the fold: ring, probation, lift), `ahead` only when the applied version is later than a recorded base.

NOT done: the Rust side of slice 2 (`Event.set` and its ~25 literals, journal parse/serialize, protocol reader, the `🧳️engine-sets` crate with the renamex_np/renameat2 directory swap, fold and gate wiring, publisher grouping, persisted Rust lineage, daemon progress); the persisted lineage ledger and snapshot `chain` field (the TS relation reads the existing persisted `histories`); deletes in sets; daemon/activity progress `sets {open, waiting, staging, held}` and the `SetGateRecord` schema; wiring of the held conflict (deviation 2). No cargo ran: the machine had 7 cargo runs at 20:2x (limit 3).

INSTALL REQUEST (ATM slice 2, adds to slice 1): TS only is complete; Rust to compile one crate at a time: `semio-framework-replica-tiers --tests` (new fns `incoming_fate`, `unproven_revert_is_stale`, `lineage_relation`, `base_guard_verdict`, `set_verdict`, `set_plan`), then engine-follow, engine. TS files: journal `🧬️schema/🔣️.json` and `🟦️.ts`, protocol, replica `🟦️.ts`, materialise, command, `🧳️change-sets/**`, `📣️conflicts/🔒️holds/**`, texts, tests listed above.

## Slice 3 (coordinator decisions of 20:2x, Rust compile and test)
- Decision 1 wired in TS: stale-writer and `holdBack` record `conflict-detected` (log `.cache/f/conflicts/events.jsonl`, `held:false`, `lost/<hlc>/<path>`), keep the local bytes under `lost/` and converge to the head; holding only where `.cache/f/conflicts/hold` exists. `--resolve --keep-local` of a converged record copies the preserved bytes back so they publish as a new put on the head. Decision 2: a set member that leaves a set is a `conflict-detected` event with reason `set`. Decision 3 (lineage `behind` for unrecorded bases) accepted until persisted Rust lineage lands. Chaos/convergence TS suites green (replica 90/0, holds 3/0, sets-fleet 5/0).
- Rust compile and tests, one crate at a time: tiers `check --tests` 0, tiers tests 28/0; engine-follow `check --tests` 0 (warnings only); engine `check --tests` 0; engine scenarios 149 pass 1 fail (`older_known_bytes_under_a_register_row...`). Fix: `unproven_revert_is_stale` treats a register row without `seenMs` as proving nothing (schema text, fixture row, TS, Rust, py); that test then passes alone (1/0). The full engine rerun and the 143/0 count were not repeated after the fix. Each crate ran once, not three times.
- NOT done: Rust slice 2 (`Event.set` and its literals, journal parse, protocol reader, `🧳️engine-sets` crate with the directory swap, fold/gate wiring, publisher grouping, persisted Rust lineage, deletes in sets, daemon progress, `SetGateRecord` schema); the held-conflict and stale-writer wiring exists only in TS, the Rust twin still keeps local and publishes on top.

## Slice 4 (FREEZE LIFTED 21:40 to RE-FREEZE 22:01)
- Rust twin of decision 1 applied: new `R/🛬️engine-follow/🔒️holds/🦀️.rs` (conflict log `events.jsonl` with the TS field names, `holds_conflicts`, `open_conflicts`, `conflicted`, `queue_resolution`, `take_resolutions`), `holds` module in engine-follow, `tend_resolutions` (called at the start of `follow_within`: converged keep-local restores the bytes kept under `lost/<hlc>/<path>`, held keep-local/take-theirs, merge leaves a clash open), the opt-in held path in `put` (`hold_back` stays the default), and the publish skip of a held conflict in the engine. Not written: the Rust stale-writer check (the incoming base needs persisted Rust lineage); Rust conflicts less than TS and never applies a stale write because of it.
- Compiled and tested once: engine-follow `check --tests` 0; engine scenarios 150 pass, 0 fail, 11 ignored (run 1 of 3). Runs 2 and 3 were stopped at 21:59 (my own pids) so no cargo runs after the 22:01 re-freeze; to do after VIEW READY: engine suite twice more, TS and Python checks three times, then slice 2 Rust (plan in `atm/rust-slice2-plan.md`, nothing of it applied to a crate, every Rust crate is in a compiling state).

## Slice 5 (after FLIGHT 85b VIEW READY 22:12; cargo waits for 85b LANDED)
Written, NOT compiled (cargo is frozen until `FLIGHT 85b LANDED`):
- Journal Rust: `is_set_mark` and `event_shape` now read an event with a valid `set` mark as the same event (the mark is set aside before the count-based shape check; malformed marks are refused); test `a_put_with_a_valid_change_set_mark_...` in `📒️journal/🧪️tests/🦀️.rs`. The mark is not kept on `Event` (no struct change, none of the ~25 literals touched); a Rust rewrite of a segment drops it. Rust never marks.
- New crate `🧳️engine-sets` (`semio-framework-replica-engine-sets`, registered in the root `Cargo.toml`, `Cargo.lock` and `📋️build-owners.json`): `Sets` table, `State`, `Member`, `verdict` over the tiers `set_verdict`, `gate_record`, `commit_set` (stage beside, fsynced ledger, per-file atomic exchange with `renamex_np(RENAME_SWAP)` on macOS and `renameat2(RENAME_EXCHANGE)` on Linux, rename pass elsewhere or when the exchange is unsupported, deletes last, rollback, `set-rolled-back`), `open_sets`, `exchange`; 5 unit tests.
- `SetGateRecord` and `SetGateCase` in the tiers schema, 6 fixture rows, `setGateVerdictV1`, `set_gate_verdict`, py oracle, TS and Rust tests; the TS gate and the Rust `gate_record` use it.
- Verified in TS/py now: tiers TS 418/0, py oracle 208 vectors 0 mismatches, sets-fleet 5/0.
Still NOT done: wiring the Rust gate into engine `follow_within` (the crate is not yet a dependency of the engine), Rust publisher grouping (Rust does not mark), persisted Rust lineage and the snapshot `chain`, deletes in sets on the TS side, daemon progress.

## Slice 6 (after FLIGHT 85b LANDED 22:32)
- Compiled and tested after LANDED: tiers 29/0 (Rust), journal 22/0 (marked event read as the same event), engine-sets 5/0 (a target that is a directory now fails the commit and rolls back instead of being exchanged).
- Hermeticity fix (coordinator, 23:1x): the loose absorb of `🌿️stage/🦀️.rs` stopped after a wall-time budget (slice/8, 7.5 s in the test), so the 100k-queue test examined 47k to 68k paths on a fast machine. The bound is now a path count: after `ABSORB_MINIMUM` (64) examined paths without a settled one the pass ends; the time cap stays as the second limit while it settles. The test passes (engine run 4). TS twin (`absorbQueuedLooseV1`) has no such bound (it returns early without a witness) and is unchanged.
- Engine suite (full): runs 1 and 2 before the fix 149 pass 1 fail (absorb), run 3 146 pass 4 fail, run 4 after the fix 147 pass 3 fail: `the_apply_class_of_every_vector...`, `the_follow_drain_rule_decides_every_shared_case...`, `the_python_reference_model_agrees`. They read `🧫️fixtures/🏷️apply-class.json` and `🌊️drain.json`, both edited at 23:04 by another lane (45000 vs 120000 expected; pack-1.pack apply class 0 vs 3), engine/follow files of ATM are untouched by that change. Posted to coordination for the owner. Runs 5 and 6 of the series are still running.
- NOT done (unchanged): engine dependency on `🧳️engine-sets` and the Rust gate wiring, Rust publisher grouping, persisted Rust lineage and snapshot `chain`, deletes in TS sets, daemon progress.

## Slice 7: the Rust set gate

- The 3 vector reds were wrong vectors: pack files are apply class 0 in TS, Rust and Python (`🏷️apply-class.json` said 3), and the drain budget is 120000 in schema and Rust (`🌊️drain.json` said 45000). Fixed in the vectors.
- TS regressions found by the drain tests and fixed: `full` was counted after the set gate; a hold with a slice budget now applies one set per turn; the gate hashes every blob (a corrupt member holds its set); `stepScheduler` bounds the materialise step. Retired-daemon and far-behind tests made hermetic or aligned with the publish-ground policy.
- Rust: journal `Spans.marks` and `set_mark_of`; `Replica.sets` and `note_marks`; `🛬️engine-follow/🧳️sets` `gate_sets` (atomic commit through `engine-sets`, a conflicting member leaves the set with a `conflict-detected` reason `set`, a bounded turn commits one set at most); 3 new engine tests.
- Engine scenarios: 153 pass, 0 fail, 11 ignored, three runs in a row. Journal 22/0. Wiring drafts: `atm-drafts/`.
- Open: Rust publisher grouping, persisted Rust lineage, Rust stale-writer check, deletes in sets, daemon progress.

- Slice 8: Rust stale-writer check (m17): Lineage::chain in journal, stale_writer in engine-follow put, test a_put_written_without_seeing_the_applied_version_is_recorded_as_a_stale_base_and_the_applied_bytes_are_kept; engine 154/0/11.

- Slice 9: deletes in sets. TS: delete members in gate (deleteStateOf, commit with null bytes), the publisher marks the delete batch; Rust: note_marks Delete, delete_state, commit with None bytes, prune. Mixed put plus delete windows still make two sets (deletes append in a separate pass). Test: the_deletes_of_a_change_set_remove_their_files_together_and_a_set_missing_one_delete_removes_none.

- Open item: large sets commit via the staged pipeline. A window above 256 files (bulk import) is unmarked as a whole, so a 300-file rename is still non-atomic; the staged apply needs a set-aware path before the bulk rule can go.

- Slice 10: room check in the set gate (TS applyGuardOfV1 plus gate hold with disk-short; Rust (budget.room)(total) in gate_sets), tests on both twins. Rust publisher grouping and the 7 test updates stay drafts (atm-drafts/) until flight 86 lands.

## Slice 11: park and unpark (one operation), roster rule, and the five parked machines

Done (TS, live, tests green): `🅿️park/🟦️.ts` (`parkV1`, `unparkV1`, `readParkV1`), CLI verbs `park <origin> [--reason]` and `unpark <origin>` in `⌨️command` with en/de texts (`park.done`, `park.already`, `unpark.done`, `unpark.notparked`, `unpark.refused`, `error.park.origin`, `error.unpark.origin`), the daemon reads `origins/<origin>/parked.json` as a sync switch (`switchOn` in `🟦️.ts`), so a parked daemon neither follows nor publishes and reports the `sync` event off; `unpark` is the lift gate (`mayReturnToActiveV1`, protocol 4) and then the daemon resumes (`sync` on). Tests: `🧪️tests/🅿️park.ts` 3/0, `📶️protocol-cache.ts` 4/0 with the roster vectors and the Python oracle, `🧪️tests/🟦️.ts` "a parked daemon neither follows nor publishes" (pass). Only active origins hold the change-set switch back (`fleetProtocolV1`).

Drafts for the Rust twins (closure, behind WRV's GREEN, not compiled): `atm-drafts/apply-park-daemon.py` (daemon `sync_on` reads parked.json + test), `atm-drafts/apply-roster.py` (`fleet_reads_sets` skips retired and parked origins + test over the roster vectors).

### The five parked machines (read-only check of the live store, 2026-12-15 about 06:45, two samples 45 s and 60 s apart)
| origin | retired.json | sync in attest | queue.incoming | cursors, manifest, files over 60 s | code digest | paused by a switch |
| g1-m02 | yes | on | 508637 | unchanged | 5b809c526004 | no |
| g1-m10 | yes | on | 853435 | unchanged | 5b809c526004 | no |
| g1-m11 | yes | OFF | 856908 | unchanged | 9f45a6f9e1b0 | yes (sync switched off) |
| g1-m16 | yes | on | 810440 | unchanged | 5b809c526004 | no |
| g1-m18 | yes | on | 880259 | unchanged | 5b809c526004 | no |
Verdict: none of the five applies or follows now (no cursor, manifest, file count or queue movement), but only m11 is paused by a switch; m02, m10, m16 and m18 run the old code 5b809c (no park record support) with sync on, so they are idle, not paused: they will read marked lines the moment they poll. To make them paused: lift their code (then the daemon honours parked.json), or run `sync --off` on each machine (a machine-local switch, not possible from the store). Nothing was written to any of them.

### Observed during the final TS rerun (not mine)
- `🧪️tests/🟦️.ts` "an offline edit written within the concurrency window..." fails with `base: null` where the test expects the sha of the applied head: WRV's register-flag/ring-base-head turn is in the tree ("an unverified register row publishes no base"); the test row needs WRV's decision.
- `🧪️tests/🟦️.ts` "the relay copies retirement records..." hits the 5 s default: after `seedV1` (0.76 s) the next `writeRetirementV1` blocks more than 4 s in `retirementWriterCodeV1` (`createCodeProbeV1()` digests the code tree of this live checkout). The probe is the attest lane's: the test should inject a probe (no timeout change).

## Slice 12: the five machines parked, `sync-off` gate verb

- Parked in the store with `parkV1` (script `park-five.ts`, by g1-server): m02, m10, m11, m16, m18, reason "out of service, unreachable; unpark only through the protocol 4 lift gate". `parked.json` exists for all five; the sets switch now ignores them.
- Risk (accepted): their old daemons ignore `parked.json` and may reject marked lines and stall. They are out of service and unparking needs protocol 4 anyway.
- Operator step: m02, m10, m16, m18 run old code with sync on, so they are idle, not paused. Pause them with `sync-off` (gate, flight 87) or `sync --off` on the machine, or lift their code. m11 already has sync off.
- `sync-off` gate verb (mesh sidecar `🕸️mesh`): schema verb enum and `Policy.verbs`, `meshSyncOffV1` (writes `.cache/f/sync.json` atomically, answers `{was}`), dispatch in `meshGateV1`, typing, two gate fixture rows (`sync-off`, `sync-off now` refused as argument-invalid). The Rust twin reads the verb table from the same schema, so it needs no code. Test: the sync-on test now also covers sync-off (writes, idempotent, sync-on lifts it). Texts: the gate notices `gate.done` and `gate.refused` are generic en/de and carry the verb. Mesh suite: 32 pass, 1 fail (the real-sshd end-to-end test, `status` exit 1 in this environment; the verb code is untouched by it).
- Ships in flight 87.
