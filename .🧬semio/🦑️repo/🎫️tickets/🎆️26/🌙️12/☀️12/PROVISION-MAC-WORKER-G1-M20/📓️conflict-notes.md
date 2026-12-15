# 📝️ Conflict Resolution Notes

## Conflict 01: `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/🧬️mutations/🦀️.rs`

### 01 grid2d text mutations codec
- Hunks 1+2 (`operation_to_dsl` / `operation_from_dsl` ChangeTileLabel/ChangeRule arms): both sides added the same arms; local used fully qualified `crate::…::snapshot::direction_token(..).to_string()`, fleet imports `direction_token`/`direction_from_token` and uses `.to_owned()`. Took fleet form.
- Non-conflicting local addition kept: `use …::change_rule::change_rule;` and `use …::change_tile_label::change_tile_label;` in `mutations_codec` (same pattern as the sibling builder imports; both builders exist in the live tree).
- Live file identical to kit `fleet`.

## Conflict 02: `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📐️resize-grid/🧬️schema/🔣️.json`

### 02 resize-grid JSON schema
- Single hunk: both sides added `x-semio-inverse-rows: { bounded: 1025 }`; local multi-line, fleet inline. Took fleet formatting.
- Non-conflicting local addition kept: `"maximum": 128` on `width` and `height` (matches the snapshot schema's 128 cap). Valid JSON checked.
- Live file identical to kit `fleet`.

## Conflict 03: `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧳️retained.rs`

### 03 bitmap retained diff apply (🧳️retained.rs)
- Local is the fleet version (PREPARED, flight, exchange, preflight_reply/close_reply) reformatted multi-line by a formatter, plus novel semantics. The token-level diff fleet→local contains only additions, so local ⊇ fleet. The 10 diff3 hunks are mostly formatting noise.
- Resolution = fleet's dense text with local's novel changes ported:
  1. `fn allocate` charges phase 3–8 vector allocations through `effect.actual()` (replaces `Vec::with_capacity`).
  2. Phase 0 closes the consumed snapshot preparation after the take: quote via `close_consumed_source_quote`, start via `begin_close_paid`, drive via new route 3 `close_consumed_source_into`, then `next()` once terminal (previously `next()` right after take).
  3. All `self.<field>.as_ref()/as_mut().unwrap()` → `.ok_or_else(invalid)?` (45 sites).
- Result is token-identical to local except for brace style. The framework APIs it uses exist in the live tree (`RetainedFieldPreparation::close_consumed_source_quote/_into`, `begin_close_paid`, `RetainedAllocationEffect::actual`, `allocation::backing::*`).
- Live file identical to kit `fleet`.

## Conflict 04: `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained/🦀️.rs`

### 04 bitmap retained mutation preparation
- Local = fleet (decide_reply/inverse_reply/close_reply/flight, the 3 diff3 hunks) plus a substantive novel rework, reformatted multi-line. A token-level 3-way merge found 0 conflicts, and every fleet-introduced token run is present in local.
- Novel local content kept, in fleet's dense style:
  - Paid allocations: `allocate`, `paid_pin_key`, and `effect` threaded into `reserve`/`scan_pin`/`finalize`/`inverse_reply`. `reserve` phase 9 is split by `reserve_phase`.
  - Bounded diagnostics: `FixedText<N>` plus `diagnostic_kind/level/code/text/target`. `reject(level,code,format_args!,format_args!)` replaces the `MutationMessage::…at(..)` builders. `diagnostic_message` materialises the message across phases 21–25 with paid allocations. `finalize` records the kind instead of formatting.
  - `birth_work` override, and `unwrap()` → `ok_or_else(refusal)?`.
- Mechanical restyle: fleet text for every token run that matches, local tokens joined densely for new runs. New items were then split onto their own lines by hand. Token-identical to local.
- Live file identical to kit `fleet`.

## Conflict 05: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/policy.rs`

### 05 gate/selection/policy.rs
- Hunk 1 (normal/shrunk admit predicates): fleet added `small` (light-lane skips the loan re-check) and lets a light-lane grant be shrunk; local added `lane-loan` and `light-lane` to the full-admit set. Took fleet form and added local's `lane-loan`.
- Hunk 2 (Choice::Admit): local stamps an `admission` trace for `lane-loan` (Choice enum, selection caller and local test `exact_lane_loan_is_stamped_and_excludes_a_light_waiter` already merged expect it) and reports `lane-loan`/`light-lane`; fleet maps a shrunk light-lane to `shrunk`. Kept both: shrunk light-lane -> `shrunk` (fleet, needed by `compiler_megabytes`), full light-lane -> `light-lane` and `lane-loan` (local test expectation), plus local `admission`.
- Unsure: the local test also asserts `admission["rule"] != "lane-loan"`, while the fleet TS/Rust decision sets trace rule `lane-loan` on loans; that test assertion may fail against fleet decision code (test file, not this file).

## Conflict 06: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts`

### 06 host-capacity/decision/🟦️.ts
- Local's only changes vs base: drop `lane-loan` from `HostAdmissionV1.rule`, key the lane-loan borrower on `admission.reason` instead of `admission.rule`, and stop stamping `trace.rule:"lane-loan"` (doc comment reworded accordingly).
- Fleet keeps rule `lane-loan` and builds on it (growth of the only running grant counts as alone: `growing`/`others`). The shared schema `🧬️schema/🔣️.json` `Rule` enum (HEAD and live) lists `lane-loan` as "the one source of admission.rule and trace.rule", and fleet tests (`🧪️tests/🧬️rule-enum`, `🧪️tests/🛤️light-lane`) assert `trace.rule == "lane-loan"`. Local looks like a pre-rule snapshot, so took fleet entirely.
- FOLLOW-UP for coordinator: the already-merged live `📏️decision/🛤️light-lane/🦀️.rs` carries the local reason-keyed form (`text("reason")=="lane-loan"`, no `trace.rule`), diverging from HEAD/fleet and from this TS mirror; it should go back to the HEAD form (`text("rule")` and the `trace` with `rule:"lane-loan"`). Likewise the merged local test in `🎫️gate/🚪️selection/🧪️tests/🦀️.rs` asserts `admission["rule"] != "lane-loan"`, which fails against the fleet decision; that line should be dropped/inverted.

## Conflict 07: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json`

### 07 native-build/admission/🧬️schema/🔣️.json
- Single hunk in `Policy.bounds`: local added `tempfailTag: "[parent-memory]"`, `tempfailPauseMilliseconds: 1000`, `tempfailPauseMaximumMilliseconds: 15000`; fleet added the full tempfail design (`tempfailMilliseconds`, `tempfailPauseMilliseconds: 5000`, `tempfailPauseMaximumMilliseconds: 30000`, `tempfailStalledRuns`, `tempfailTag: "[admission-tempfail] "`, `holderCheckMilliseconds`) and documented it.
- Equivalent change done differently: took the fleet form. The live admission Rust (`TEMPFAIL_TAG = "[admission-tempfail] "`, test `a_wait_past_the_bound_is_a_tempfail` checks the schema tag) and `🔁️tempfail/🟦️.ts` / cargo hooks read the fleet keys; `[parent-memory] ` stays a separate `PARENT_MEMORY_TAG` constant in code, so the local tag value would break the schema/constant equality.
- Fleet's removal of `alone` and additions (`Bounds`, tempfail/disk-full evidence) kept. Result is identical to fleet; JSON validated.

## Conflict 08: `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️canonical-edit/🦀️.rs`

### 08 one-item/publication/lifted/canonical-edit/🦀️.rs
- Single hunk (sealer wide/narrow window telemetry): both sides added `note_seal_window` calls; fleet passes raw indices (`1`, `0`/`2`), local passes the typed `SealWindow::{Refused,Wide,Narrow}`.
- The live `🏪️store/🧵️canonical-edit/🧳️source/🦀️.rs` already carries local's `pub(crate) enum SealWindow` + `note_seal_window(kind: SealWindow, ..)` (and its telemetry test), so the fleet integer calls would not compile: took fleet's file and ported the local typed calls.
- Kept fleet's `quoted=...widened_demand(demand,retained,wide)` line (fleet-only, outside the hunk).
- FOLLOW-UP (outside this file): the already-merged live source file LOST fleet's `widened_demand` (trait method at HEAD line ~70 and impl at ~277) because local was an older snapshot. It must be restored there or this file will not compile.

## Conflict 09: `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/🧬️hydration-types-constructors-and-drive/🦀️.rs`

### 09 store/document/history/hydration/hydration-types-constructors-and-drive/🦀️.rs
- Single hunk in `diagnostic()`: local added the mutation receiving cursor state (`mutation=(ready,domain_failure,terminal_empty)`, `constructing`, `output`) to the stall report; fleet appended `last_wait=[..]` (new `last_wait` field).
- Kept both: fleet's file (incl. `last_wait` field and `from_verified_pack`) with local's `mutation`/`constructing`/`output` fields inserted before `diagnostic`, `last_wait` last.
- The cursor methods come from `OpBinaryReceivingCursor` (already used on the same cursor at fleet lines ~397/433); `mutation_constructing`/`mutation_output` exist in fleet.

## Conflict 10: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts`

### 10 PluginRuntime/handle-turn-drive/🟦️.ts
- Local: factored timer and job-completion effect routing into `publishBackgroundTurn` (adds reply/unsolicited channel partition, capacity guard, `scope.unsolicitedHostEffects.publish`) and threaded an `invocation` flag through `deliverJobCompletionTurn` / `commitReservedToolJobWhileSerialized`.
- Fleet: added a `reserved` flag to `deliverJobCompletionTurn`; a reserved job's completion turn that answers a fault (no `OperationCompleted`) settles the job's operation via `settleOperationFault` (new imports `faultDisplayMessage`, `decodePackValue`, `settleOperationFault`, `typedOperationFaultError`).
- Resolved: kept local `publishBackgroundTurn` and `invocation`; moved fleet's refusal settlement into it behind a new optional `reserved?: bigint` (job id). `deliverJobCompletionTurn(..., port, invocation, reserved = false)` passes `reserved ? job : undefined`; the reserved drive calls it with `(…, invocation, true)`. The fleet's inline comment became part of the docstring (no comments inside bodies).
- Order kept: fault settled before pending effects/outcomes are queued, as in fleet.

## Conflict 11: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🔌️surface-bridge/🟦️.tsx`

### 11 Interpreter/surface-bridge/🟦️.tsx
- Two hunks (imports + `surfaceKindSceneFromLanes`): both sides added the same function to reassemble a surface spine with its lane texts. Local cast via `Canvas2dScene` and fell back to `sceneFromLanes(..., surfaceKindSceneLanes(kind) ?? [])`; fleet casts `as never`, keeps a lane-less spine untouched and has the full docstring.
- Equivalent change done twice: took fleet entirely (no `Canvas2dScene` import needed).

## Conflict 12: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧾️bounded-proof-and-factory-registry/🦀️.rs`

### 12 plugin/declaration/job/bounded-proof-and-factory-registry/🦀️.rs
- Single hunk: both sides added the same enum variant `EphemeralWrite` with differently worded docstrings.
- Equivalent change: took fleet entirely (fuller docstring).

## Conflict 13: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs`

### 13 plugin/document/document-archive-load/🦀️.rs
- Local's only change: the paged-parent constructor takes `members` and `require_current_document`, seeds `DocumentArchivePack { members, .. }` and passes `require_current_document` to `PagedArchiveParent::new`.
- Fleet made the same change (plus taking `DocumentArchiveParentPages` instead of the verified archive) and continued: hydration-work stall witness (`note_hydration_work`, `hydration_sequence()`, extra `document_archive_load_completed` argument), `validate_paged_step`/`validate_donor`, and test updates.
- Equivalent change, fleet is a superset: kept fleet entirely.
- FOLLOW-UP (outside this file): the already-merged live caller in `🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs` (~line 859) lost fleet's `.into_pages()` on `archive.take().expect(..)` (local was an older snapshot); fleet's `new_paged` takes `DocumentArchiveParentPages`, so that line must get `.into_pages()` back or it will not compile.

## Conflict 14: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-laws/🏗️registered-app-construction-and-typed-operation-settlement/🦀️.rs`

### 14 plugin/testing/artifact-app-laws/registered-app-construction-and-typed-operation-settlement/🦀️.rs
- The whole-file conflict is a line-ending artefact: fleet (and HEAD) store this file with CRLF (last line ends in a bare CR), base/local use LF. Ignoring CR, only two real changes exist.
- Fleet (lines ~279-469): `TypedOperationTurnCost` gains `publication_copied_items`, `operation`, `publication_stage` (drops `Copy`), plus `command_cost_trace()` and the census/trace capture. Kept.
- Local (close path): `close_registered_fixture_app` issues a close event stock right after `fixture_end_turn(cx)?` (`OriginalFixtureCaller::event_stock()`, then `fixture_succeed_event_stock` when the return budget is bound, else `testkit::issue_initiating_event`). Absent from fleet; ported into the fleet bytes with CRLF.
- `fixture_succeed_event_stock` is re-exported by the parent module (`pub use fixture_dispatch_steps_and_document_loading::{.., fixture_succeed_event_stock, ..}`) and reached via `use super::*`; `testkit::{return_budget_is_bound, issue_initiating_event}` exist in `🧵️job/⏱️context/🧪️testkit`.
- Fleet's CRLF endings kept so the result differs from the live file only by the two inserted lines.

## Conflict 15: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/📤️emit/🦀️.rs`

### 15 plugin/instance/dispatch/staging/emit/🦀️.rs
- Single hunk: both sides destructure the new `ephemeral_writes` field of `Emit` and refuse it on this (untyped dispatch) route. Local raised `Fault` code `interactive-job.ephemeral-lane-unmigrated-route` with a count; fleet uses `plugin_sdk_fault(..)` right after the destructure.
- Equivalent change done differently: took fleet entirely.

## Conflict 16: `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🚦️verbs/🌱️replica-join-verbs/📦️packages/🦀️rust/Cargo.toml`

### 16 replica-join-verbs Cargo.toml
- Hunk: local added `semio-framework-replica-operations` (and kept lock/boundary/git deps); fleet replaced lock/boundary/git with `semio-framework-replica-engine-base` and rewrote the description.
- The local operations dependency only served the `🧲️adopt` module, which the fleet deleted on purpose; `🌱️seed-join` does not use `replica_operations`.
- Chose the fleet file unchanged (dropped the adopt dependency).

## Conflict 17: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🟦️.ts`

### 17 unit-cache lane pool placement (TS)
- Hunk: both sides added `lanePoolVerdictV1` (place/wait/refuse twin of the native `room_verdict`).
- Fleet form is newer: it adds `reserveBytes` (growth + free floor) and a non-optional `freeBytes: number|null`; the fleet already has the verdict test and Python oracle reading `room.json`.
- Local differed only in an optional `freeBytes` and the `@see` target; equivalent change made differently, so chose the fleet file unchanged.

## Conflict 18: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs`

### 18 native cargo lanes (Rust)
- Hunks: both sides introduced `Verdict`/`room_verdict`, `Room.waiting`, `Made.waiting` and a waiting branch in `acquire_pooled_lane`.
- Fleet version is the superset: reserve/growth bytes, free floor, percentile estimate with crate key, `StorageFull` refusal, waiting poll loop that says the wait once, `poolWaiting` with reclaimable/growth placeholders.
- Local-only detail: its `poolWaiting` text named the lane holders (`{holders}`); the fleet replaced that message and schema shape, so it was not ported.
- Chose the fleet file unchanged.

## Conflict 19: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🏊️pool/🦀️.rs`

### 19 native lanes pool tests
- Hunks: local added the `waiting` column of the room vectors, a verdict-vector test and a child test that refuses a lane larger than the image and then waits; fleet did the same with `growthBytes`, `floorBytes`, a 6-argument `room_verdict`, an incremental-mode test and a child test that only covers the wait.
- Took the fleet file and ported the one novel local assertion: inside the child test, while lane `a` is held, `take(.., 50_000, ..)` must fail with `ErrorKind::StorageFull`, the bilingual `cannot hold a new lane` / `kann keine neue Lane halten` text, and leave the pool untouched.
- Renamed the child test (and its `child(..)` driver call) to `..._and_one_that_never_fits_is_refused` to reflect both cases.

## Conflict 20: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🧫️fixtures/🧱️room.json`

### 20 room.json fixture
- Hunks (16): local added `waiting: null` to every room row, flipped one row to waiting, added 5 wait/refuse/place room rows and a `verdict` array of 7 rows.
- Fleet already carries `waiting` on every row, its own 7 `verdict` rows of the same kinds, and 8 more room rows (growth, free floor, 01:05/01:26/01:40 incidents); fleet rows also carry `growthBytes` which the local rows lack.
- Equivalent change made differently; chose the fleet file unchanged (consistent with fleet code 18, tests 19, schema 21, TS 17 and the Python oracle).

## Conflict 21: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧬️schema/🔣️.json`

### 21 native lanes schema
- Hunk: both sides added a `poolWaiting` message; local named `{holders}`, fleet has `{reclaimableMib}`/`{growthMib}` and matches the fleet code in 18 and the test text `waits for room` / `wartet auf Platz` in 19.
- Fleet also added `pool.estimate` and `incremental` policy used by the fleet code.
- Chose the fleet file unchanged; the local `{holders}` message is dropped together with its (dropped) code.

## Conflict 22: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🧪️tests/🦀️.rs`

### 22 broker tests
- Hunk: both sides appended tests at the end of the file; fleet added the cold-class source-size/taxonomy/module-closure tests, local added `a_missing_or_stale_warden_is_calm_so_an_idle_unit_can_wait_out_its_bound` and `scheduling_wakes_the_waiters_only_when_it_started_a_unit`.
- The local tests are novel (not in git history of the file) and target APIs the fleet broker still has: `effective_warden`, `Availability`, `available_admission` returning `(true, "waited-out")` after `waitMilliseconds` 180000, `Shared::new`/`lock`/`schedule -> bool`, `Config` and `Entry` fields unchanged.
- Resolved = fleet file + both local tests appended after the fleet tests.

## Conflict 23: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🧬️schema/🔣️.json`

### 23 shared-worktree tiers schema
- Hunks: local is an older snapshot: it lacks `publishGrounds`/`rejudgeVerdicts` and their definitions, carries `horizonSeconds`/`nowMs` instead of `floorMilliseconds` for the stale-base guard and publish code 2 instead of 3.
- `horizonSeconds` was added in commit 771 and replaced in 772/773, so these local lines are history, not novel edits; none of the local differences are new content.
- Fleet adds ancestry, git blob, older-copy, rebaseline, held-put and breach-authority cases on top of the base.
- Chose the fleet file unchanged.
- The live file changed after the kit was made: `olderCopies`/`OlderCopyCase` were replaced by `baseGuards`/`BaseGuardCase`, and set cases plus `SetPolicy` were added. Resolved against the live file, so `resolved` is a copy of the live file.

## Conflict 24: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/💽️persist/🦀️.rs`

kept-fleet-entirely: the local version is a stale Dec 13 snapshot (written before the fleet refactor); every novel local line is an older form of code the fleet now holds elsewhere (🧾️manifest-proof/🧮️digest, 📒️journal/🔭️rounds, 🧷️packgate, 🔏️rules, 💽️engine-persist with the newer basis none/journal/save; entry.mjs boot version 36 < fleet 42 with takeoverV1 and bootChannelPolicyV1 present).

## Conflict 25: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🔏️rules/🦀️.rs`

kept-fleet-entirely: the local version is a stale Dec 13 snapshot (written before the fleet refactor); every novel local line is an older form of code the fleet now holds elsewhere (🧾️manifest-proof/🧮️digest, 📒️journal/🔭️rounds, 🧷️packgate, 🔏️rules, 💽️engine-persist with the newer basis none/journal/save; entry.mjs boot version 36 < fleet 42 with takeoverV1 and bootChannelPolicyV1 present).

## Conflict 26: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🦀️.rs`

kept-fleet-entirely: the local version is a stale Dec 13 snapshot (written before the fleet refactor); every novel local line is an older form of code the fleet now holds elsewhere (🧾️manifest-proof/🧮️digest, 📒️journal/🔭️rounds, 🧷️packgate, 🔏️rules, 💽️engine-persist with the newer basis none/journal/save; entry.mjs boot version 36 < fleet 42 with takeoverV1 and bootChannelPolicyV1 present).

## Conflict 27: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🧾️proof/🦀️.rs`

kept-fleet-entirely: the local version is a stale Dec 13 snapshot (written before the fleet refactor); every novel local line is an older form of code the fleet now holds elsewhere (🧾️manifest-proof/🧮️digest, 📒️journal/🔭️rounds, 🧷️packgate, 🔏️rules, 💽️engine-persist with the newer basis none/journal/save; entry.mjs boot version 36 < fleet 42 with takeoverV1 and bootChannelPolicyV1 present).

## Conflict 28: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs`

kept-fleet-entirely: the local version is a stale Dec 13 snapshot (written before the fleet refactor); every novel local line is an older form of code the fleet now holds elsewhere (🧾️manifest-proof/🧮️digest, 📒️journal/🔭️rounds, 🧷️packgate, 🔏️rules, 💽️engine-persist with the newer basis none/journal/save; entry.mjs boot version 36 < fleet 42 with takeoverV1 and bootChannelPolicyV1 present).

## Staleness Check

All six rows flagged by 📜️staleness.py keep the applied version: each local version already holds the fleet line in an equivalent or extended form (qualified paths, locale parameter, child $ref, to_string on impl Into<String>); the hub label was qualified as the fleet does because the import is missing.
