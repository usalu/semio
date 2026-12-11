# FEM command cost: where the 1.5 to 3.5 s guest floor comes from (2026-12-09)

Native only (cargo, `C:\t\cc`, `-j 4`, no wasm, no browser). Numbers are deterministic counts of the retained-clone ledger (copied items and bytes) and of fixture turns; no wall clock decides a law. The browser was NOT run: the browser effect is a prediction from the item counts (the interactive host grants 64 items and 1 MiB of copy per turn, so turns follow items).

## Verdict

1. The floor is not data. The retained command inputs (snapshot, config, history, interaction, hover) are `Arc` roots shared by the job, not deep copies: `ingress` is the same 290 KB for `setCamera`, `addNode`, `patchNode` and `removeSelection`, and it does not grow with the document (law below). The window-config store does not re-encode anything either: the state is about 100 bytes. The preview-partition machinery (`OriginalWindowPreviewEpoch`) is only entered by the tool-machine follow, which is idle for these commands.
2. The cost is the number of bounded units the retained pipelines spend per command, and two framework defects multiplied it:
   - **Canonical sealing was token granular.** `ArtifactStoreCanonicalSource` quoted a wide hash window (about 14,000 work units per advance, 23.8 M for one `setCamera`) but the effect it opened was funded with only the quoted copy of one tree step, so the seal cursor chained a single canonical token per advance: 1,557 hash advances for a camera edit of about 1 KB. Config stores, and with them every window-config publication, pay this; document edits do not.
   - **Command qualification scanned the declared tool catalog one row per unit.** `OriginalToolQualification` compared one catalog row (at most 64 bytes) per funded unit: about 35 units of 8 items and 6.5 KB for every typed command and every framework action, 230 KB per command.
3. A click in the 3D viewport pays the window-config path as well: OrbitControls reports start and end for a press that moved nothing and the host answered with a debounced `setCamera` for the unchanged pose. That is the 2.65 MB and 1.2 MB first turns the selection probes saw. The host now drops a camera equal to the last dispatched (or the scene's) pose.

## Before and after (3D editor, demo document, native debug, interactive host grant: 64 items and 1 MiB copy per turn)

`turns` are fixture settle iterations (one maintenance, one publication and one result drain each) plus reserved job and commit units; `host turns` count the turn renewals the host would issue (the same meter the gumball law uses).

| Command | turns before | turns after | items before | items after | bytes before | bytes after |
| --- | --- | --- | --- | --- | --- | --- |
| setCamera | 192 | 84 | 20,716 | 8,416 | 3,886,847 | 1,988,644 |
| select node (second pick) | 10 + 148 reserved | 10 + 146 reserved | 532 | 530 | 193,516 | 193,516 |
| addNode | 19 | 19 | 1,080 | 1,016 | 644,385 | 591,931 |
| patchNode | 19 | 19 | 1,180 | 1,036 | 713,113 | 595,089 |
| removeSelection (1 node) | 19 | 19 | 1,278 | 1,102 | 754,568 | 610,316 |

Host turns (turn renewals, the meter of the gumball law), after: setCamera 380, select 278, addNode, patchNode and removeSelection 120 each. The 2D editor measures the same after the fixes (the same framework paths): setCamera 79 turns, 7,872 items, 1,871,752 B (the first camera write of a window 127 turns, 10,866 items, 3,357,414 B: partition birth), select 10 + 146 reserved turns, 530 items, 193,509 B, addNode, patchNode and removeSelection 19 turns, about 1,016 to 1,056 items, 591 to 607 KB. There is no 2D "before" run: the fixes landed before the 2D profile was built.

Per phase of the same commands (settle section, after): window-config publication 1,584,925 B (document edit publication 198,062 B); maintenance about 100 KB for every command; typed ingress about 291 KB (38 units) for every command.

Window-config publication breakdown (the `setCamera` rows), before and after:

| Store publication branch | advances before | advances after |
| --- | --- | --- |
| preparation (clone edit and seal) | 2,311 | 799 |
| canonical seal, hash traversal | 1,557 | 45 |
| canonical seal, semantic and identity traversals | 58 | 58 |
| preparation: base record clone | 219 | 219 |
| preparation: field-set edit (mutation clone and exchange) | 304 | 304 |

## Fixes (framework, shared by every FEM app and every other config store)

1. `🧵️canonical-edit/🧳️source`: `ArtifactStoreCanonicalOwner::widened_demand` quotes the copy credit of the wide hash window together with its work, so the effect that runs the window chain is funded for every byte it moves; `ArtifactStoreOneItemSealer::advance` quotes through it. The digest is unchanged (the existing law `canonical_store_sealer_chains_hash_tree_steps_in_a_wide_window_to_the_same_digest_in_fewer_turns` covers the byte stream).
2. `🎮️command/🎟️typed/🎟️proof`: `OriginalToolQualification::search` plays one funded unit of the catalog search (up to 256 rows or 4 KiB of compared verb bytes) without mutating the source; `demands` quotes exactly what `advance` then performs. A command qualifies in one unit instead of one per catalog row.
3. `🌐️World3dHost`: `shouldDispatchWorldCamera` keeps a camera equal to the last dispatched or scene pose (and projection) away from the guest.
4. Smaller: the reserved job copies an input page of 4 KiB per step when its grant funds it (was 64 bytes), and original command metadata copies 1 KiB per unit; neither changes today's counts (the strings and the selection payload are under 64 bytes) and they stay as the page-granular rule.

## What the measurements ruled out

- Retained inputs: `ingress` bytes are independent of the command and of the document size.
- Window-config store re-encode: the window state is a camera and five flags; its edit is the generic field-set apply cursor.
- Preview partitions: not on the path.
- Selection copying the document: a pick copies 193 KB (530 items), all of it fixed per command, and its cost does not grow with the document once the history view cache is warm (law).

## Remaining cost and the design that closes it (not done)

- **Window-config edits still clone two tiny `Copy` records through retained-clone cursors**: 219 advances for the base record and 304 for the mutation. A `Copy` fast path in `RetainedClone` (one paid unit for a plain-data record) or `WindowConfigReplaceEdit` for the whole-record camera config would remove about 500 of the remaining 799 preparation advances. Both touch the value derive or the persisted mutation schema, so they need a wasm rebuild and a schema decision.
- **Camera on the `WindowTransient` lane.** Not started: the host already keeps the live camera local (zero guest turns per tick), and the only guest write is the debounced commit; a transient lane adds a model-window transient owner per app (schema, pack, text, mutations, registration) and changes nothing until the host sends live ticks. The write at gesture end is the persisted config write, so the closing fix is the cost of that write (above).
- **Selection** pays 146 reserved units per pick on the native fixture (89 job step crossings, 57 commit units). The browser coarsens crossings (`step_coarse`, 256 micro steps), so the commit units and the 8 magic-prefix steps are what remain to batch.
- **Typed ingress** is 38 units and 291 KB for every command: the rest are struct-move quotes (a 51 KB `PendingLatestWinsCommand` hand-off, 16 to 21 KB source and metadata frames).
- `ArtifactCommandWork` input needs (skip snapshot, history and interaction) would save nothing today: the inputs are `Arc` roots and no input shows up in any phase. Declaring them stays a refactor for when an input stops being shared.

## Test status

- 3D `editor_app` whole suite after the fixes: 123 passed, 2 failed (`gumball::a_snapshot_is_cold_so_a_superseded_preview_retires_in_one_step`, `gumball::a_pointer_tick_costs_a_small_constant_number_of_host_turns_under_the_browsers_issued_grant`; both assert the demo snapshot is cold and count parked gumball previews, which none of the changed paths touches; not compared against a clean baseline).
- 3D and 2D `command_cost::` (profile and three laws each): all pass.
- The framework crates I changed (`semio-plugin-command`, the store one-item publication) are not members of the cargo workspace the agent can reach (the repo launcher generates their test packages), so their own unit laws (`original_tool_qualification_hands_back_the_same_original_declared_registration`, `canonical_store_sealer_chains_hash_tree_steps_in_a_wide_window_to_the_same_digest_in_fewer_turns`) were NOT run; both paths run in every command of the two editor suites above.
- `camera-dispatch-idempotence.test.ts`: 5 pass (`bun test`).

## Profiler and laws

- `TypedOperationFixtureReceipt::turn_costs` (per settle turn: stage, items, bytes, work, wall, maintenance and publication shares, publication stage), `settle_framework_reserved_admission_counted`, and the thread-local ledgers `take_maintenance_unit_costs` (ladder unit), `take_batch_branch_costs` (batched publication branch), `take_preparation_phase_costs` (retained-clone preparation phase), `take_seal_traversal_costs` and `take_seal_windows` (canonical seal), all re-exported from `artifact_app_laws`.
- `✏️editor/🧪️tests/⏱️command-cost` in the 3D and the 2D editor: `command_cost_profile_*` prints the table above (`--nocapture`, `SEMIO_COMMAND_COST_TRACE=1` adds per-turn rows and the ingress trace) and three laws per app:
  - `a_camera_commit_costs_a_bounded_window_config_write_independent_of_the_document`: ceilings on turns, host turns, items and bytes, document bytes untouched, and the same cost on a document 30 nodes larger;
  - `a_selection_pick_copies_no_document_and_costs_the_same_on_a_larger_document`;
  - `a_single_entity_edit_costs_its_delta_and_not_the_document` (add, patch, remove).
  The ceilings are the measured values plus about 15 percent: they pin the gain and the proportionality, they do not yet meet the target of a few turns (see above).
- `World3dHost/🧪️tests/🧩️component/camera-dispatch-idempotence.test.ts` (bun, 5 tests).

## Files

Changed or added (relative to `C:/semio/🧰️framework/🛍️products/💻️os/🔨️modules` unless absolute):
- `🏪️store/🧵️canonical-edit/🧳️source/🦀️.rs`, `🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️canonical-edit/🦀️.rs`, `🏪️store/🧬️snapshot-clone/🦀️.rs`, `🏪️store/⚙️engine/🧳️bundle/🦀️.rs` (fix 1 and ledgers)
- `🔌️plugin/🎮️command/🎟️typed/🎟️proof/🦀️.rs`, `🔌️plugin/🎮️command/🎟️typed/📥️admission/🦀️.rs` (fix 2 and the metadata page)
- `🔌️plugin/⚛️reactor/💼️jobs/🏛️reserved/🦀️.rs`, `🔌️plugin/⚛️reactor/🏃️runtime/📥️staging/🔌️reactor-app/🛠️runtime-helpers/🦀️.rs`, `🔌️plugin/🪜️maintenance-ladder` consumers: `🔌️plugin/🧵️instance/🏁️close-maintenance/🪜️maintenance-ladder/🦀️.rs`
- `🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs`, `🔌️plugin/🧵️instance/🦀️.rs`, `🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/{📬️typed-operation-unit,🔁️stall-witness-and-unit-advance}/🦀️.rs` (stage markers, diagnostic checkpoint, measured reserved settle)
- `🔌️plugin/🧪️testing/🧪️artifact-app-laws/{🦀️.rs,🏗️registered-app-construction-and-typed-operation-settlement/🦀️.rs,🎟️fixture-dispatch-steps-and-document-loading/🦀️.rs}`, `🔌️plugin/🧪️testing/📦️packages/🦀️rust/Cargo.toml`
- `📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/{🔭️scene-schema/🟦️.ts,🧭️fit-and-presence/🔸️meshes-ref/🟦️.ts,🧪️tests/🧩️component/camera-dispatch-idempotence.test.ts}`
- `C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/{⏱️command-cost/🦀️.rs,🔬️app/🦀️.rs}` and the same under `◻️2d`
- Ticket inputs: `cmdcost-test.sh`, `cmdcost-test2d.sh`, `cmdcost-retry.sh`.

## Round 2 (2026-12-10): Copy fast path, batched reserved units, tightened laws

Native only again (`C:\t\cc`, `-j 4`, no wasm, no browser). Same fixture, same host grant.

### What changed

1. **Copy fast path in `RetainedClone` (framework).** `#[retained_clone(bitwise)]` on a `Copy` struct or enum now also selects the one-step `ScalarCursor<Self>` as the clone cursor instead of the per-field `RetainedRecordCursor` row machine (`✨️derive/🧬️retained-clone`, enums now carry the native-copy witness too). Applied to `Viewport3dOrbit`, `Viewport2d`, `Fem{2,3}dGumballConfig`, `Fem{2,3}dModelWindowConfig` (now `Copy`), its `Patch`, its `Update` payload and its `Mutation` enum. `Update.patch` is no longer a `Box` (the wire form is unchanged: `Box` is transparent to the schema). Window-config preparation: base-record clone 219 -> 1 advance, edit (mutation clone, take, exchange) 44 -> 8 advances; preparation total 799 -> 286.
2. **Selection runs fewer turns, not a different path.** Why a pick runs a reserved job and commits at all: `interactionSelect` is a framework-reserved route. The host admits it as a `SpawnJob` effect, the job echoes the raw verb bytes (16 one-byte magic-prefix steps, the page copy, the source close), and the commit (`step_framework_reserved_commit`) applies the verb to the session interaction snapshot, which is already ephemeral and local-only (no document write, no window-config publication; the commit only validates the revision witness and records the history row). The job and the commit exist for the host contract (latest-wins retirement, cancellation lease, revision witness); the cost was that every micro step and every commit unit was its own turn. Two fixes: the magic prefix is one step (a page of the grant, not one byte per step), and `step_framework_reserved_commit` runs every unit one turn's grant, fuel and progress fund (at most 256), like the job driver; the fixture driver renews a turn only when the grant or fuel ran out or a step made no progress. Removing the job for host picks altogether (inline fold, `permit: None`) would drop the revision witness and the cancellation lease and changes the host protocol, so it is NOT done here.
3. **Document edits: no change.** Add, patch and remove one node still cost 19 turns, about 1,016 to 1,102 items and 592 to 610 KB, independent of the document size. The profile shows where it sits and none of it is document-proportional: ingress 291 KB / 38 units (struct-move quotes of `PendingLatestWinsCommand` and friends, identical for every command), maintenance 96 to 113 KB (the ladder units u0, u8, u25 run every turn), publication 198 KB (digest 51 advances 24.6 KB, item-close 18 advances 11.3 KB, fold 18 advances) and a per-turn fixed tax of about 20 to 40 KB and about 100 items in the typed-operation publication turn. Cutting that needs a redesign of the per-turn quote/ladder work (the next step), not another local fix.
4. **Laws tightened** to the new values plus about 15 percent (3D and 2D `⏱️command-cost`).

### Before and after (3D editor, demo document, native debug, host grant 64 items and 1 MiB copy per turn; the 2D editor measures the same)

| Command | turns before | turns after | host turns before/after | items before | items after | bytes before | bytes after |
| --- | --- | --- | --- | --- | --- | --- | --- |
| setCamera | 84 | 47 | 380 / 232 | 8,416 | 4,312 | 1,988,644 | 1,345,342 |
| setCamera, first write of a window (2D) | 127 | 95 | - | 10,866 | 7,295 | 3,357,414 | 2,802,827 |
| select node (second pick) | 10 + 146 reserved | 26 + 4 reserved | 278 / 200 | 530 | 523 | 193,516 | 193,516 |
| addNode | 19 | 19 | 120 / 120 | 1,016 | 1,016 | 591,931 | 591,928 |
| patchNode | 19 | 19 | 120 / 120 | 1,036 | 1,036 | 595,089 | 595,086 |
| removeSelection (1 node) | 19 | 19 | 120 / 120 | 1,102 | 1,102 | 610,316 | 610,313 |

2D after (same laws): setCamera 47 turns / 232 host turns / 4,301 items / 1,317,133 B; select 26 + 4 turns / 200 host turns / 523 items / 193,509 B; addNode, patchNode, removeSelection 19 turns, 1,005 to 1,045 items, 590 to 607 KB.

Per phase of `setCamera` (3D), preparation advances: before 799, after 286 (source 18, mutation-source 18, clone-cursor/clone/take/handoff/close about 10, edit 8, close-edit 4, build 53, canonical seal 174). The seal (174 advances: hash 45, identity 39, semantic 19, admit-edit 14, admit-authority 14, other 33) and the per-turn publication tax are what remain: the settle runs 28 preparation turns of about 112 items each, of which only about 10 items per turn are preparation advances.

### Not done (next)

- **Per-turn tax of the typed-operation publication turn** (about 100 items and 20 to 30 KB per turn, for every command): this, not data, now bounds setCamera (47 turns) and every edit (19 turns). The window-config preparation spends about 10 advances per turn; funding the turn for more advances (or quoting the ladder units u0/u8/u25 once per turn instead of once per advance) is the lever.
- **Canonical seal of a tiny record still takes 174 advances** (hash window per advance is a few hundred bytes of copy credit); a `Copy` config seal in one funded window would remove about 150.
- **Selection** still waits 26 settle turns after the commit (retirement of the job, the permit and the result outbox, about 80 ladder units of 6 KB); the cold first pick is 82 + 4 turns.
- **Inline host picks** (no job, no commit) as described in item 2 of the changes.

### Test status (round 2)

- 3D `editor_app` whole suite after: 123 passed, 3 failed: `gumball::a_snapshot_is_cold_so_a_superseded_preview_retires_in_one_step` and `gumball::a_pointer_tick_costs_a_small_constant_number_of_host_turns_under_the_browsers_issued_grant` (both failed before this round, see above; both assert the demo snapshot is cold) and `gumball::tmp_cold_probe` (a temporary probe test of another agent: `sealed source requires original granted handback`, not touched by this round).
- 3D and 2D `command_cost::` (profile and three laws each): pass at the old ceilings (`cmdcost-a2.log`, `cmdcost2d-a2.log`); see the end of this section for the run at the tightened ceilings.

Final check of the tightened ceilings: NOT run green. After the suites, a concurrent edit of `📡️replication/📡️wire/🕹️interaction` (`DomainSelection`: `deny_unknown_fields` on serde without `#[value]`, missing `ToValue`/`FromValue`) broke the build of both editors (not part of this round). The ceilings are the measured values above plus about 15 percent and the same laws passed at the old, looser ceilings; re-run `cmdcost-test.sh command_cost` and `cmdcost-test2d.sh command_cost` once that file builds. 2D `editor_app` whole suite after: 145 passed, 1 failed (`model_window::live_visual_replay_is_deterministic_and_bounded`: one live overlay step yields 128,783 bytes of layers; a visual-overlay law, no clean baseline taken, not on a path touched here).

## Round 3 (2026-12-10): where the 19 turns of one document edit go (no cost change landed)

Native only (`C:\t\pq`, `-j 4`, no wasm, no browser). The first runs waited for a broken workspace (a serde/value derive consistency sweep by another agent: `DomainSelection`, `ArtifactDialect`, job source schemas, sqlite schema, guest contract; three rebuild rounds until it compiled). Baseline at the start of this round (3D, demo document): addNode 19 turns / 120 host turns / 1,005 items / 591,049 B, patchNode 19 / 120 / 1,025 / 594,207 B, removeSelection 19 / 120 / 1,045 / 607,142 B. These are the Round 2 values; nothing changed them.

### Added: per-turn publication unit census in the trace

`settle_registered_typed_operation_within` now prefixes each trace row with `units[...]` (the `typed_operation_unit_census` delta of that turn's publication step: store, page, retirement, worker, latestWins, idle). `SEMIO_COMMAND_COST_TRACE=1 cargo test ... command_cost_profile` prints it for setCamera #2 and addNode.

### Turn anatomy of addNode (19 settle turns), measured

| turns | what runs | items | what bounds it |
| --- | --- | --- | --- |
| t0 | 12 latest-wins units (ingress hand-off to the registry) | 26 | items |
| t1 to t8 | worker lifecycle of the typed command: producer build (10 items), refused-source admission (2 turns), session start, 3 job-step round trips | 1 to 21 per turn, 10 turns of 1 item | NOT items: each turn ends after one state change followed by a step that makes no progress (`1, 0, 0` item pattern, gate none, fuel and grant untouched), so it waits on the worker pool; and the receipt family flips between `preparation` and `close` (`worker_step_is_closing` is true for a pending admission because `session_rejected` is set) |
| t9 to t11 | worker session close: 133 one-item retirement steps (`ArtifactRetainedCommandJob::close_one_original`: emit, wire work, completion, 5 snapshot roots) | 63 + 63 + 8 | items (grant 64 per turn) |
| t12 to t16 | store publication: digest 51, item-close 18, fold 18, preflight 4, result pages (11 + 11 ACK units) | 60, 60, 25, 50, 19 | items |
| t17, t18 | operation retirement and command-idle maintenance | 63, 8 | items, maintenance tail |

Per phase of the 1,005 items: ingress about 240 (38 typed ingress units, outside the settle loop), publication and worker 480, maintenance ladder about 280 (u0 worker pump 36 KB, u8 snapshot read returns 25 KB, u25 18 KB).

### What was tried and ruled out (all native, measured)

1. **Worker drive tolerating state-only steps.** `drive_typed_operation_worker` ends its slice at the first step that copies nothing. Letting it run one more step changed nothing (19 turns, same items): the step after a state change makes no progress at all. The flag census at each step (`outcome`, `semantic`, `resume`, `terminal`, session present) shows the zero steps are waits on the worker job pool (all flags false, session present), not hidden transitions. Reverted.
2. **Both receipt families in one turn.** Would merge the producer, admission and session turns, but `PluginExchangeOutput::collect_original_receipts` takes at most one receipt family per publication window and `bind_window_posting` binds the posted copying to that one family; a second family in the same turn breaks that binding. It is a host protocol change, not a local fix. Not done.
3. **Raising the per-turn grant.** `MountedOwnerPolicyV1::INTERACTIVE_COMPONENT` (64 items) is a measured frame budget (`2026-10-12-publication-perf.md`). Not a lever.

### Why a few turns is not reachable by a local change

The 19 turns are the sum of (a) about 8 turns of worker-pool round trips and receipt family flips whose item cost is 1, (b) about 11 turns of item-bound retirement and publication of per-field owners. Neither shrinks by a constant. The design that does:

1. **Inline execution for bounded one-shot commands.** A command whose contract is bounded and instant (add, patch, remove one entity, set camera) needs no worker job: the producer build, the refused-source admission, the session, the three job-step round trips, the 133-step session close and the outcome acknowledgement all go away (about 14 of the 19 turns, about 400 of the 1,005 items). The `publish_original_emission_run` path already publishes a direct emission through the caller loan; what is missing is a declared `ToolExecutionShape` that routes a bounded command there, with the revision witness and the cancellation lease kept (the lease already rides `MountedTypedCommandFullOperation`).
2. **Plain-data retirement leaf.** `Emit`, the wire work page and the five snapshot roots retire one field per step (the 133 steps). A `RetireOwned` leaf attribute for plain-data fields (the retirement analogue of `#[retained_clone(bitwise)]` from Round 2, the `🍃️leaf` module is the natural home) would turn each owner into one paid step: about 100 items.
3. **Batching the store publication quotes** (digest 51 and item-close 18 advance once per mutation item) is proportional to the delta already; it is 20 percent of the items and does not grow with the document.

Laws: unchanged. The add, patch and remove ceilings (22 turns, 140 host turns, 1,270 items, 700,000 B) are already the measured values plus about 15 percent; there is no new value to tighten to.

### Files (Round 3)

- `C:/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-laws/🏗️registered-app-construction-and-typed-operation-settlement/🦀️.rs` (unit census in the trace rows)
- Ticket inputs: `pq-test.sh`, `pq-retry.sh` (lane `C:\t\pq`).

## Round 3 (2026-12-10): Build repair, tightened ceilings verified, suites green

Native only (`C:\t\cv`, `-j 4`, no wasm build).

### Build repair

The editors did not build because the first-party value derives now refuse a type whose `#[serde(...)]` and `#[value(...)]` attributes disagree (`deny_unknown_fields`, `rename_all`, `rename_all_fields`), and a refused derive leaves the type without `ToValue`/`FromValue`. `DomainSelection` was the first of a chain; the fix is always to declare the same on both, serde is carried alongside by design. Fixed:
- `📡️replication/📡️wire/🕹️interaction/🦀️.rs`: `DomainSelection` gets `deny_unknown_fields` on `#[value]`.
- `🧬️schema/🗿️artifact-reference/🦀️.rs`: `ArtifactDialect` had it on `#[value]` only, serde now declares it too.
- `🎭️actor/🎟️retained-turn/💼️job/{📥️source,🖥️execution,🤝️provider}/🦀️.rs`: 6 types, `deny_unknown_fields` on `#[value]`.
- `🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema/🪶️sqlite/🦀️.rs`: 5 types, `#[value]` mirrors the serde attributes.
- `🔌️plugin/🧬️schema/🔁️persistent-local/🦀️.rs` and `🔌️plugin/🧬️guest-contract/🦀️.rs`: `JobStep` `#[value]` gets `rename_all_fields = "camelCase"`.
- `🔌️plugin/⚛️reactor/📸️checkpoint/🦀️.rs`: 3 types, `#[value(deny_unknown_fields)]`.

### Ceilings

- 3D `command_cost::`: 4 passed at the tightened ceilings (setCamera 47 settle turns, 232 host turns, 4,301 items, 1,344,460 B; addNode 19 turns, 1,045 items, 607,064 B). Margin to the ceilings kept as set (measured plus about 15 percent), no ceiling change.
- 2D `command_cost::`: 4 passed.

### Suites

- 3D `editor_app`: 125 passed, 0 failed (the temporary `gumball::tmp_cold_probe` and the two other gumball tests pass in this tree; not touched).
- 2D `editor_app`: 145 passed, 1 failed before the fix, 146 after.
- `model_window::live_visual_replay_is_deterministic_and_bounded`: not a regression, an obsolete (wrong-metric) bound. The production file `🖼️structure-and-live-layers/🦀️.rs` is unchanged since 2026-11-28. The test (changed 2026-12-09 from a wall-clock bound to a size bound) measured `format!("{layers:?}").len()`, the Rust `Debug` text of the JSON value tree, which is 2.3 times its wire form. Probe: 523 layers (2 per each of the 256 fields, 1 region, 9 assembling, 1 status), 55,406 B on the wire (the real payload, under 64 KiB), 128,783 B as `Debug`. The overlay is linear in its input and bounded. The law now asserts the exact layer count (one per region, assembling element, two per field, plus the status) and the 64 KiB bound on the wire encoding (`pack_json::to_string`).

### Hub

`cargo check -p semio-hub-fem-component` (native, `🌎️hub/🧩️compositions/🏗️fem/🧩️component/📦️packages/🦀️rust`) finishes clean. A first run failed with `semio_plugin::ArtifactBoundedOneShotInputs` not found in the 2D editor: a concurrent edit of the `semio_plugin` re-exports landed during that run; the second run, with the re-export in place, is green.
