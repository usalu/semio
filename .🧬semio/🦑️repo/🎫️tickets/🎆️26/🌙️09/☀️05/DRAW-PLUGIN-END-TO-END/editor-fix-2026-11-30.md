# Draw Editor Fixes (2026-11-30, source-only, nothing compiled or run)

Bases: [F] = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, [E] = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`, [T] = this ticket folder.

## 1. `eight_concurrently_admitted_nudges_all_settle_and_move_eight_steps`

Status: FIXED IN SOURCE (hypothesis proven by reading, not by a run).

Cause: the fixture refuses a Preparation receipt whose grant is wider than `policy.preparation` (`artifact-app-laws/…settlement/🦀️.rs:433`). Of the nine producers of `publication_ownership_progress` and of the latest-wins `pending.receipt`, eight record the grant of the PUMPING turn (`cx.retained_grant()`), only `mounted-run-and-pump` narrows it with `original_plugin_turn_grant(self.mounted_policy.preparation, …)`. One nudge per settle is pumped inside a capped turn and passes; eight admitted before a settle are pumped by the unit ladder with the raw turn grant (`advance_typed_operation_publication_unit`, `let retained=cx.retained_grant()`), which feeds `advance_latest_wins_command_one`, the store-batch admissions and `publish_*_run`.

Fix: `advance_typed_operation_publication_unit` narrows once at the top: `retained = original_plugin_turn_grant(self.mounted_policy.preparation, cx.retained_grant())`. Every receipt recorded under it is now within the authored preparation policy, as the fixture invariant demands. Idempotent for the pump (it narrows again by the same policy). No source-text law matches the old line (grepped).
File: [F]/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🔁️stall-witness-and-unit-advance/🦀️.rs

Residual risk: if the red persists the message now prints `grant {..}, authority {..}` (the fixture line already does), which names the axis. Browser flake (rapid nudges dropping steps): the shell key chain and stale rerun are already in source; the guest-side concurrency is the same ladder, so this fix is the candidate for it too, unverified in a browser.

## 2. `unit_tests_2::envelope_laws::*`

Status: NOT PROVEN from source; decode refusal is recorded, root cause of the worker `Fault` for an edit-bearing envelope is still unknown.

- Source check: `ArtifactEnvelopeDecodeRefusal::{WorkerFault{detail_bytes},CompletedWithoutTicket,SourceRejected}` is stored by `get_or_insert` on both the `Fault` and the `Complete`-without-ticket arms and surfaced by `artifact_store_replacement_refusal` (ingress `🧵️instance/📄️docs/📥️staging/🚪️ingress/🦀️.rs:516`, composer API `:193`). `drive_drawing_load` prints it as `[TRACE] Drawing live envelope load faulted: {refusal}` and the two `assert_eq!(…Ready, "…refusal: {:?}")` messages carry it. So the next run names `artifact-envelope.decode-worker-fault` or `…completed-without-ticket` instead of `None`.
- `kind=other` in the `[DEBUG] a2` lines is `Ok(Some(PreviewReady|CheckpointReady|Yield))`: `Ok(_)=>None`, the decode keeps pumping. `kind=complete` is handled; `kind=fault` is the failing branch. The worker-detail payload is a `RetainedJobPayload`, so only its length is recorded (copying it would spend retained grant); a detail text needs a bounded payload reader, not done.
- Removed the dead `A2_OUT` block (it computed `kind` and printed nothing since the print was removed). File: [F]/🗃️document/📨️envelope-decode-and-ingress/🦀️.rs.
- Observation for the owner: only edit-bearing envelopes fault (assets-only passes). The Drawing fixture's edit is `{"id":"drawing-retained-edit-final","forwards":[hex],"inverse":[],"sequenceNumber":1,"startedAt":"2026-08-23T00:00:00.000Z","line":null}`; the Generation 3D fixture with the same shape (`inverse: []`, `startedAt: "1"`) loads. Differences: `startedAt` format, a `forwards` array of one RenameLayer on a NESTED layer (`Path` inside group `Nested`). Next step is to run `envelope_laws` once and read the new refusal line.

## 3. Browser layer items (source state)

| Item | Source state | Evidence |
|---|---|---|
| layer-row drag reorder (moveLayer) | FIXED in source, needs restage | layer tree `.drop_action(dropOnLayerTree)`, every row carries `{"layerId"}` under `TREE_ROW_REORDER_MIME` ([E]/📌️panels/🗂️layers/🦀️.rs:111,165), TS tree `handleDrop` dispatches `{…payload,targetId,dropPosition}` (`node-tree/🟦️.tsx:281-296`), args bridge `dropOnLayerTree` defaults `layer_id`,`kind` empty (`🌉️args-bridge:88`), handler dispatches to `move_layer::handle`, manifest and bounded-commands rows present |
| catalogue drop (dropLayerKind / dropOnLayerTree) | FIXED in source, needs restage | same union command; `(true,false)` branch calls `drop_layer_kind::handle`; the TS drop accepts a foreign `application/x-semio-*` payload on a reorder tree. Residual: `dropPosition` is only `before|after` from the TS tree (a catalogue drop on a group's inside is not offered) |
| selection not restored after undo-of-delete | FIXED in source, needs build | `revalidate_and_persist_interaction_state` keeps pruned selections (`interaction_pruned_selection`) and reinstates them on the next `DocumentChange` (`🖼️render/📥️staging/🧭️interaction/🦀️.rs:209-238`), cleared on picks (`:363`); the undeclared-`vortex` filter (`selection-domain.patch`) is also applied |
| inspector 17b two rapid edits | FIXED in source (TS, live): stale commands are re-invoked up to 8 times in lane order (`program-dispatch/🟦️.ts:77-175`) for the program and direct actor routes; Inspection patches use both routes. Not re-run in a browser. A server-side rebase of property patches was not done |
| pen double-click commit flaky in en | FIXED in source (TS): `input-order.patch` is applied (`registerGestureLaneV1` in `layers-session`, `runAfterGestureLanesV1` around the keydown dispatch in `document-transfer-ref`), so Enter waits for in-flight pointer lane items. Needs a browser run |

Nothing in items 3 was found broken in source; no file changed for it.

## 4. Coverage added

Native (crate `semio-s-artifact-draw-drawing-editor-tests` unless noted):
- `shape_ellipse_drag_commits_one_ellipse_layer_and_requests_utility_reset`, `shape_line_drag_commits_one_line_layer_and_requests_utility_reset` ([E]/🧪️tests/🔬️unit/✋️gesture-laws/🦀️.rs, new helper `drag_shape`): full command path press, move, release, one artifact publication, geometry kind, reset to `selectDirect`.
- `delete_layer_undoes_as_one_edit_and_ignores_an_unknown_id` and `edit_fill_changes_the_fill_as_one_undoable_edit` ([E]/🧪️tests/🔬️unit/🧰️utility-laws/🦀️.rs): `deleteLayer` no-op on unknown id and undo/redo round trip over the layer id list; `editFill` type-to-gradient round trip against `edit_fill()` as oracle. `editPath` already had `path_join_conversion_position_and_translation_each_undo_as_one_edit` (join, convert, position, translate) and a simplify test.
- Language-agnostic fixture `[E]/🧪️tests/🧫️fixtures/🔷️shape-drags/🔣️.json` (rect, ellipse, line, reversed, horizontal, sub-pixel drags) read by `shape_drags_commit_the_fixture_primitive_with_its_geometry` (crate of `[E]/🧪️tests/🔬️canvas-tool/🦀️.rs`, `include_str!`, pure `DrawingSession`) and by the TS twin `shape drags agree with independent box and line geometry` in `[E]/🧪️tests/🔬️canvas-tool/🟦️.ts` (three.js `Box2`/`Line3` as third-party oracle).

Browser: two rows added to [T]/journey-tools-keyboard-28.mjs (written blind from source ids, unverified): `editPath: Inspection simplify …` (`drawing-inspector.path.simplify`, geometry changes, one undo restores the digest) and `editFill: Inspection fill type gradient …` (`drawing-inspector.fill.type` option /Linear/, stop controls appear, one undo restores). `deleteLayer` has no UI route (internal agent command only), so it has native laws only.

## Run list (coordinator)

| Package | Filter |
|---|---|
| `semio-s-artifact-draw-drawing-editor-tests` | `eight_concurrently_admitted`, `shape_ellipse_drag`, `shape_line_drag`, `delete_layer_undoes`, `edit_fill_changes`, `envelope_laws` |
| package of `[E]/🧪️tests/🔬️canvas-tool` (the `canvas-pointer-down` command tests) | `shape_drags_commit_the_fixture_primitive` |
| TS | `bun test` on `[E]/🧪️tests/🔬️canvas-tool/🟦️.ts` |
| framework regression for the narrowed grant | `semio-plugin-tests-09-2` retained-command / latest-wins laws (grant assertions `assert_eq!(grant, policy.preparation)` stay valid) |

Compile risks to read first: the new laws assume `Fill: Clone + PartialEq + Debug`, `DrawingShapeBody.{rect,ellipse,line}` public `Option` fields, and `session.sample(..)` returning `Result<Emit,_>` (all read from source, uncompiled).

## Confidence

Item 1: medium (cause read from source and the earlier Update 5 analysis agree; one-line narrowing). Item 2: low (only diagnosability, no root cause). Item 3: medium-high that source is complete, restage and runs pending. Item 4: medium on compile (uncompiled), high on intent.
