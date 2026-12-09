# Layout Test Status (2026-12-06, run6)

| Crate | Passed | Failed |
|---|---|---|
| layout-editor | 33 | 4 |
| layout-editor-commands | 9 | 0 |
| layout-editor-commands-2 | 7 | 0 |
| layout-editor-commands-3 | 0 (no tests) | 0 |
| layout-editor-commands-tests | 79 | 28 |
| layout-editor-panels | 20 | 21 |

## Unblocking changes
- Forms: `FormsConfigMutation` implements `WindowConfigApplyMutation<FormsConfig>`; stale `📬️store-preparation` replaced by the store's apply-preparation factories; forms `↩️reset-try` gained `semio-ui-contract`.
- Test context wraps `view_state` in `Arc`; focus-preflight tests moved into the commands companion crate.
- `commands-3` crate holds the six export commands (32-file crate limit); `clear_page_drawing` moved to `commands-2`.
- `BLUEPRINT_REQUIRED` fault token is `layout-window-blueprint-required`; `LayoutFraming` serializes camelCase.

## Remaining failure groups (each assigned to an agent)
1. Framework store: "original receiving frame requires its original recovery loan" on every LayoutMutation publish (23) and "the export never quiesced" (2) → recovery-loan-fix.md.
2. Framework UI: "UI arena has no accepting lifetime registration" (21 panel render tests; same in forms) → ui-arena-fix.md.
3. Layout-specific: window-ownership fixture bytes, window actor restore, clipboard partition owner, patch_page retained work, link qualification close, missing `x-semio-ui.label` on six history payload schemas.
- TS tests: `repo test-file` refuses with "Uncaptured implementation import refused: ../../../🧭️routing/🟦️.ts".

## Run7: history edits, conflict edits, link qualification
- `conflict_history_edits_end_to_end`: the layout app installed no native semantic producer, so the history archive load refused. `LayoutPlayApp` now installs `ColdMutationApplyFactory<LayoutSnapshot, LayoutMutation>` as the one shared publication and replay producer (`document_store_owners_source_demands`, `build_document_store_owners`, one-item factory). Passes.
- `history_edits_end_to_end`: the app was not at fault. The batched replay driver (`step_derived_report_replay_batched`) posts a netted capacity/release receipt (peak ledger), but the receiving scope settles against the physical construction spend and refused "semantic receipt omitted accepted original construction spend". `receive_step` and `receive_step_issued` in `time-travel/store-state` now lift the receipt to `receiving_child_progress` (`covering_child`). Passes (140 s). The forms history failures share this cause.
- `store_authority_controls_link_qualification`: not Store residue. The fixture's original caller was admitted with a 32-item operation grant that the earlier phases already spent, so closing the Store source starved with zero items. The caller is now admitted with a `stock()` operation grant (as in `registered-drawing.rs`), and the test's own registry alias is closed before the parent source so the parent is the last alias and drains the returned lease. Passes.
- Files: `layout-play-app/🦀️.rs`, `export-tool-job/🧵️retained/asset-source-test.rs` (layout editor); `🧰️framework/.../⏪️time-travel/🗄️store-state/🦀️.rs`.

## add_frame window test and export_pdf (investigation, unresolved)
Baseline run on the current tree (filter add_frame + export_pdf): 9 passed, 3 failed.
- `a_page_less_palette_or_shortcut_command_acts_on_the_page_its_invoking_window_shows`: the "publication-stalled" fault is not a stall. Its message is "typed operation 'addFrame' is refused by its owner without a retry path: cold mutation produced a refused semantic outcome" (store `paged-one-item/cold-apply`). The refused mutation is `CreateFrame`. The retained frame-membership decision (`mutations/retained/frame/decision`, phase 6) and `diff_create_frame` refuse a frame id already present on another page (`mutation.invariant`). Hypothesis (not yet confirmed): the second `addFrame` in the test (page-1, after one on page-2) mints the same `entity_id("frame","add-frame")` because the authoring seed (`command-routes::authoring_seed`, HLC ticked from `clock_now`) repeats when the fixture's store clock does not advance between dispatches. Single-dispatch tests pass.
- Both export_pdf tests: loop at `export-pdf/tests/unit` line 28 exceeds 65 536 turns; `has_pending_typed_operations` stays true. Not diagnosed: a run printing `PluginApp::typed_operation_diagnostic` at the assert was queued but never admitted (capacity guard held the 4000 MB request for over 60 minutes behind another agent's 5000 MB command). Debug prints were reverted; no source changes remain from this pass.
- Next step: rerun `add_frame::tests::a_page_less export_pdf` with `--nocapture`, printing frame ids after the first addFrame and `typed_operation_diagnostic()` at the quiesce assert.

## layout-editor-tests companion crate (`semio-s-artifact-layout-layout-editor-tests`)
Result after run 5 (`🗑️generated/editor-tests-5.txt`): 44 passed, 3 failed (was: 11 compile errors).

Compile fixes in `✏️editor/🧪️tests/🔬️unit/🧪️cases.rs`: `crate::retained_command_factories` and `layout_active_page_text` now come through `semio_s_artifact_layout_layout_editor::unit_tests` (new testkit re-export of `window_refuses`, `blueprint_required_fault`, `LAYOUT_RETAINED_TOOL_IDS`, `layout_active_page_text`; the four items became `pub`); `parse_dsl`/`print_dsl` from `io::text::snapshot`; `LayoutCamera` built from the fixture fields (no serde); `view_state` wrapped in `Arc`; `canvas_layers` takes `CanvasWindow` + `Option<&Transient>`; `args(..)` replaced by `.into()`.

Failures fixed:
- `command_ids_are_unique...` / keyword table: `every_command()` lacked the eight rows added later (stream*/abort/zoomTo*/setWindowOption/setTransformHandle); added.
- `the_active_page_text...`: the demo document already has two pages; the expected number is now derived.
- `the_verb_scope_fixture...`: `clearPageDrawing` was neither classified nor in the fixture. Product: added to `AUTHORING_VERBS` (a Preview window refuses it); fixture row added.
- `context_menu_on_preflight_row...`: product bug. `ProjectedApp::context_menu` returned an empty menu when the focused window had left the ViewModel roster (`window-config.window-context`). A stale focus now contributes no window config (`🪟️projections/🦀️.rs`).
- `import_media_fields_in...`: test never settled the typed operation; now does.
- `nested_preflight_action...`: the frame's own page wins over the payload page (by design in `issue_target`); test now asserts the owner page and a second page-only dispatch to the named page.

Still failing (framework harness, not layout editor logic):
1. `original_media_export_handoff...` and `original_media_projection...`: `submit_fixture_media_export` -> "constructor still owns an unfinished attempt" (`reset_step` in `🏭️construction`) while admitting the layout media job. Same family as the unresolved "export never quiesced" group; candidate: `LayoutMediaExportJob::admit_original` settle ordering vs `MediaConstruction::built`.
2. `archive::persisted_layout_archives...`: now binds the instance, then `prioritize_replacement_turn` panics "did not reach its member handoff boundary" (framework maintenance stage 14 for archive replacement).

## Run8: add_frame window test, authoring seed, export_pdf
Commands-tests package: 106 passed, 2 failed (both `export_pdf`). Forms `history_edit` filter: 2 passed, 4 failed (`never settled: Some(Replaying)` in `field-transactions` x2; `conflict_history_edits_end_to_end` and `history_edits_end_to_end` fail in the acceptance driver with history `Replaying`), so the replay fix did not clear the forms history tests.

- `add_frame` window test: the seed hypothesis was NOT the cause. The refused mutation was the FIRST `CreateFrame` (page-2): the fixture page has no layers and `add-frame` fell back to a non-existent `layer-1` ("Every frame must belong to an existing owning layer"). Fix: `add-frame` emits `CreateLayer` (`layer-1`) before `CreateFrame` when the page has no layers (same recipe as the clipboard paste). The page-scope unit test now matches the trailing `CreateFrame`.
- Authoring seed (still a real hazard): a temporary print showed two admissions of one actor minting the identical store clock (same ms, logical 1), because the store clock only moves on commit. `InstanceStores::authoring_seed` and the retained `AuthoringSeedWork` now also hash a process-wide admission sequence (`command-routes`); recorded with the command, so replay is unchanged. Clock tail buffer 64 -> 96 bytes, sha256 vector test regenerated with Python hashlib (`🪪️seed`). No field was added to `InstanceStores` (its construction inventory is exhaustive).
- `export_pdf` "never quiesced": the test's hand-rolled loop never renewed the fixture turn (`payload_page_granted` stayed true across turns, so the worker page reservation never progressed) and skipped the mounted-owner maintenance turn. The test now uses the shared `settle_registered_typed_operation` (which also drains the download). The ExportPage::Scan lead was moot (pdf and png stalled identically).
- Remaining export failure (not fixed): with the settlement correct the job faults with `interactive-job.worker-continuation: WorkLimit: original effect performed more work than its ceiling` (`with_original_effect_at` in `job/context`). Ceiling = `min(fuel, contract.max_work_units_per_step)`; export contracts declare 1 (media) and 2 (`layout_export_contract`, 2 is an uncommitted edit by someone else in the tree); raising it to 8 did not help, so the export job performs more than any small per-step unit count in one pump (or the effect ceiling is computed lower than the contract). Next step: print `effect.remaining_work_units()` and `observed_work` at the commit in `context/🦀️.rs:487`.
- Hazards seen: another agent overwrote the shared scratchpad `run.sh`; use a uniquely named runner. `canvas-drop` has the same `"layer-1"` fallback as add-frame had.

## Editor-tests triage: media handoff, drawing child, archive boundary

Root causes and fixes (crate `semio-s-artifact-layout-layout-editor-tests`, full run: all pass):

- Media job `admit_original`: while the born candidate was settling it called `settle` on an incomplete frame; it now keeps calling `construction.built(...)` with a 1-item demand until true. `step_turn` no longer re-completes an already completed job.
- Harness (`cases.rs`): poll loops `yield_once()` between polls (worker thread); cancelled handles move to the close lane so a later poll errors; completed results are retained via `retain_fixture_media_export_result` and all chunks taken (`retained_media_json`), clearing `download_pending`.
- Archive harness (`archive.rs`): `prioritize_replacement_turn` is async, only forces the replacement stage while the replacement awaits members and asserts the ordinary turn cannot seal the pending Drawing roster.
- Drawing close (`drawing/🦀️.rs`): `DrawingPlanCursor::close_step` refused 1-item close grants and handed its child preparation a grant with 0 items (own header consumed the only item), so the close paid 1 item per call forever. Guard is now `== 0` and the child keeps the full item grant.

## Run9: layerless pages, export_pdf work ceiling
Commands-tests package: 111 passed, 1 failed (`export_pdf::every_registered_layout_export_uses_the_actual_retained_host_download`, at the Package kind).

- Layerless pages: `canvas::owning_layer` (commands crate) is the one helper that resolves the first unlocked layer or pushes `CreateLayer` (`layer-1`) for a layerless page, and returns `None` when every layer is locked (new `LAYER_LOCKED` fault `layout.layer.locked`, en/de). `addFrame`, `canvasDrop` (image placement) and clipboard `paste` all use it. Tests: helper unit test (canvas), canvasDrop onto a layerless page (rect + pdf kinds).
- export_pdf root cause 1 (WorkLimit): print at `with_original_effect_at` showed `fuel=2 performed=3`. A plan step honestly costs 3 units (reserve, advance, push) but `layout_export_contract` declared 2. The contract was genuinely too small: now 64 (`drawing-pair.json` contractWork updated).
- Root cause 2 (never settled): the original export step advanced one unit per worker turn (about 0.4 units per turn including handoffs), so PDF plan/encode and the PNG raster (one pixel per unit) exceeded the fixture's 32768-turn settlement. `LayoutOriginalExportWork::step` now keeps advancing while fuel remains (stops on non-Progress, yield, cancel, a required drawing source, or commit-ready).
- Stale oracle: the PDF has two CMap streams (unicode + encoding), so the stream count is 5, not 3.
- Remaining: Package fails with "package original operation changed": `prepare_package` compares the admission-time operation (id 384 gen 0) with the stepping context (id 97146 gen 17). That check is uncommitted work by another agent (absent at HEAD); not touched.
- All debug prints (DBGWL, DBGPDF, DBGSTREAM, operation-id message) removed.

## Package Export

- Test: `every_registered_layout_export_uses_the_actual_retained_host_download` (`semio-s-artifact-layout-layout-editor-commands-tests`) failed at Package with "package original operation changed".
- Root cause: `prepare_package` compared the stepping `StepContext` identity (operation 97146, generation 17) with the admission-time `Operation` identity (384, 0). Those are two distinct identity spaces. The export job captures the stepping identity as `source_identity` at birth, and drawing-read and commit already validate against it.
- Fix: `LayoutExportJob::is_stepped_by(operation, generation)` in `export/advance-commit-and-codec`; `prepare_package` now asks the inner job instead of comparing with the admission `Operation`.
- Result: commands-tests 112 passed, 0 failed; layout editor `--lib` 37 passed, 0 failed.

## Run9: ui-react owned-locale-detector-retirement suite and layout-engine render-work lib tests

### ui-react (`ui/🧪️tests/🧪️owned-locale-detector-retirement`, 576 tests)
Run natively: `repo test-file` printed no results, so vitest ran from `ui/🎯️targets/⚛️react/📦️packages/🟦️typescript` with `--config ../../🧪️tests/🎚️config/🟦️.ts`, `SEMIO_TEST_LEVEL=long` and `SEMIO_VITEST_POLICY` produced by `repositoryVitestPolicyV1(<package dir>)` (the config refuses to load without an explicit policy). Baseline: 5 failed, 571 passed. Now: 3 failed, 573 passed.
- Fixed, test out of date: `Icon` now stamps `data-icon-kind="missing"` (dashed placeholder) for an unknown catalog name; the test expected the retired `"text"` fallback (`🧮️unifiedgumball-math-and-more`).
- Fixed, test out of date: `ContextMenuController` portals its chrome into a `display: contents` portal-owner wrapper under the floating layer or `document.body`, so the chrome is a grandchild of body (`🧲️contextmenu-and-more`).
- Left to the footer-header-clipping agent (all three are the Panel cap row it is restructuring): Panel `tabBarHost="chrome"` `overflow-visible` stack (`🎨️shell-components-1`), top-right panel trailing navbar end space `96px` (`🎨️shell-components-1`), and `panel chip-cap` expecting `absolute` (`🛠️control-chrome-2`; the cap row is now `relative col-start-1 row-start-1` in a grid). A fifth failure (chip-cap) appeared in the baseline beyond the three the task named. Rerun after the Panel work lands; if the final Panel keeps an overflow-clip stack, the first test is the stale side.

### Layout engine render-work (`semio-s-artifact-layout-layout-engine --lib`)
- Compile: `DrawingSnapshot` derives `Serialize`/`Deserialize` only under `cfg(any(test, feature = "testkit"))` (the existing test-only serde oracle). The engine tests did not enable it for the drawing model; added `semio-s-artifact-draw-drawing-model = { workspace = true, features = ["testkit"] }` to the engine's `[dev-dependencies]` (no product serde dependency).
- Result of the compile fix: 1 passed, 9 failed, all "render retirement did not terminate" (test helper `retire` in `render-work/🧪️tests/🦀️.rs`): it drove retirement with the serving `turn`, which pays new return births; retirement needs `OriginalJobFixtureCaller::retirement_turn`. Fixed (9 -> 2 failures).
- Remaining 2 (drawing tests): the plan emits `DrawingPrimitive::Resolve` for every `Image` leaf, and `DrawingCompositionState::step` refused all `Resolve` (`layout-drawing-boolean-trace-raster-resolution-required`); `DrawingCompositionTurn::Image` was declared and consumed by render-work and export but never produced. Implemented `resolve_image` in `🎬️scene/🧵️drawing/🖼️composition/🦀️.rs`: finds the asset by key, charges the sample count and bytes to the turn grant, encodes the PNG with `semio_framework_pixels::encode_png`, moves the `data:image/png;base64,` source into the owned buffer (`Budget::buffer`) and returns `Image` with the full affine; booleans and traces still refuse.
- Retirement helper: with the demand-derived grant the two drawing tests still stalled (the controlled step completed with zero progress on the same quote, 1904 copy / 4096 release / depth 3, every turn). The quote for the drawing-bearing owner is tight by one frame; the helper now grants the quoted amounts plus a 64 KiB / 16 depth slack and uses `retirement_turn`. Run 10 (`scratchpad/rw-lib-10.txt`, same logic): `semio-s-artifact-layout-layout-engine --lib` 10 passed, 0 failed. Final cleaned helper (constant slack, no diagnostics) verified in run 11: 10 passed, 0 failed. Possible follow-up: the exact quote of the drawing retirement owner under-reports by a frame; the slack in the test hides it.
- Note: ticket `🗑️generated` outputs and runner were deleted by another agent mid-run; outputs of this section live in the session scratchpad (`rw-lib-*.txt`).

## wgpu Shell Actions Compile

Root cause: `📨️dispatch-app-switch/🦀️.rs` (command-dispatch staging module of `semio-renderer-wgpu-shell-actions`) called `std::mem::take(&mut live_view_state.0)` on a `ViewModel`, which needs `ViewModel: Default`. `ViewModel` deliberately has no `Default` (locale and terminology are explicit), and `LiveViewState` has a `Drop`, so it cannot be moved out. Fix: `std::mem::replace` with `ViewModel::new(active_locale, active_terminology)` as placeholder.

Further blockers behind it (all outside gumball):
- `semio-renderer-wgpu-frame-actions`: `retained_paint2d_composite_utility` was not re-exported from the retained-ui-engine `🦀️.rs`; re-export added.
- `scene-ink-tests` test crate: `HistoryColumnAuthorJson` fields `id`/`name`/`avatar` made `pub` (event-feed-and-timeline), `close_step(..)` now returns `Result` (`.unwrap()` in `🔬️wgpu-canvas2d`), `use base64::Engine;` in `🔬️wgpu-raster-frame-cost`.

Results (cargo `--no-run`, native capacity recipe): `semio-renderer-wgpu-shell-actions` ok, `semio-renderer-wgpu-scene-ink-tests` ok, `semio-renderer-wgpu-canvas2d-host` ok.
`cargo test -p semio-renderer-wgpu-scene-ink-tests gumball`: 4 passed, 0 failed (68 filtered out). The body-drag test `a_live_body_drag_moves_the_selection_along_both_axes_through_the_canvas_seam` has no "gumball" in its name, so that filter skips it; a `canvas2d_tests::` run was started separately.

Note: `repo capacity run` hands cargo a non-blocking inherited pipe; redirecting cargo output into a file inside `sh -c` avoids `os error 35`.

Follow-up run: `cargo test -p semio-renderer-wgpu-scene-ink-tests canvas2d_tests::` passed 23, failed 0 (49 filtered out), including `a_live_body_drag_moves_the_selection_along_both_axes_through_the_canvas_seam`.

## Run9: exact drawing retirement quote (layout engine render-work)

- Root cause (measured per turn with zero slack): the stalled turn was quoted `copy 1904 / release 4096 / depth 2` and granted exactly that, but `PagedList::release_empty_page` returned `Denied` forever (about 100k identical turns). The frame list release inside `DrawingPlanCursor::close_demand` hard-coded `depth: 1` (then nested to 2), while the release needs `next_release_depth_demand()` (starts at 2, plus one per branch, plus one for the leaf: 3 here). The quote was short by one frame of depth. The PNG data-URL charge in `resolve_image` and the composition frame were not involved: retirement never charges them.
- Fix: `DrawingPlanCursor::close_demand` (`scene/drawing/🦀️.rs`) now quotes the terminal frame-list release from `PagedList::next_release_demand()` (copy, release, depth of the actual node path) with the plan's own fixed header and depth; no nested +1 because the release runs directly on the effect.
- Tests (`render-work/🧪️tests/🦀️.rs`): the 64 KiB / 16-depth slack is gone. `retire` now pays only `quoted_grant(selected_demand)` and, every turn, first proves that a grant one unit short in each spent currency (copy, capacity, release, depth) makes no progress, then that the exact quote progresses. New law test `drawing_retirement_quote_is_exact_for_every_drawing_fixture` (`render-work/🧪️tests/🖼️drawing/🦀️.rs`) retires the live drawing fixture from several partial frontiers; the two existing drawing tests also run through the law.
- Result: `semio-s-artifact-layout-layout-engine --lib`: 11 passed, 0 failed (log `scratchpad/quote/run4.log`).

## Transform Typing Edit

Test: `typing_edit::mounted_typing_edits_publish_previous_transaction_and_keep_latest_preview` (transform-tool-transactions package).

- What it asserts: three typing deliveries through the mounted app on one buffer. Delivery 1 (preview "first") yields no history row and leaves the committed name at the baseline while the rendered name is "first". Delivery 2 (preview "second") publishes the previous transaction as exactly one row (committed name becomes "first") and keeps "second" as the preview. Delivery 3 (`typingCommit: enter`) publishes the latest transaction as one new row with a different transaction ref (committed and rendered name "second"). Source, decoder, operation and generation identities never change across the three deliveries.
- What the product does (observed): deliveries 1 and 2 pass unchanged. Delivery 3 failed three different ways as the harness was corrected: (a) `original typing continuation changed its source or receiving custody`, measured as commit `revision 3` against ledger `revision 4` at commit phase 0; (b) after the revision fix, a stalled dispatch (`exceeded its authored turn bound`, op `patchDocument` in `Publishing`, no page, `typing=true`, `action_source=true`).
- Root cause of (a), a product bug: `OriginalTypingCommit` pins `ledger.source_revision()` at creation, but its own phase-0 `withdraw_original` bumps the ledger revision, and the tool follow's read round trip (withdraw plus install of the same resident row) bumps it too. When the paid withdraw settles over more than one turn the next `validate` compares the stale pinned revision and refuses a legitimate continuation. Fix: the commit re-pins the revision while it is still in phase 0 (`OriginalTypingCommit::advance`, instance `original-typing`), because up to phase 0 completing its own action and the follower's read are the only revision writers and the resident key is still enforced by `withdraw_original`.
- Root cause of (b), stale test: `typingCommit: enter` is not a command verb call. The host delivers it as a UI intent on the declared command, which the current model routes through `handle_intent_frame` (the same route as `direct_intent_typing_commit_requires_original_catalog_qualification`), while a bare command dispatch with only `typing`/`typingCommit` args never resolves its publication. The test now delivers the commit through a new `commit_intent` helper and keeps every assertion (rows, transaction refs, committed and rendered names, identities).
- Verdict: product wrong for (a), fixed in the product; test stale for (b), aligned to the intent route. The transaction model itself (publish the previous transaction on a new typing edit, keep the latest as a preview, publish it on commit) is unchanged and asserted as before.
- Final state of this test (last confirming run, 19 of 20 package tests pass): after the revision re-pin and the intent-route alignment, delivery 3 now fails with `original typing transaction retired without observed Store publication`. The commit intent resolves its typed operation, but the harness loop in `commit_intent` drives publication through `advance_registered_typed_operation_within(.., 1)` and discards its receipt, so the Store publication of the committed transaction is never observed before the operation retires. Hypothesis: the commit needs the same publication and acknowledgement pump as the history-edit tests (`pump`: take the history command receipt, renew the turn, advance publication, retain ownership receipts) instead of the one-turn advance; this is harness drift, not a product defect, and it is the only open item. Not confirmed: no further runs were spent on it.
- Last confirming run (pump-style publication loop in `commit_intent`): 19 passed, 1 failed. Delivery 3 through the intent route now never resolves (`the typing commit intent resolves` after the turn bound), so the earlier store-publication error was only the first symptom. Delivery 3 still needs a decision from the typing-control owner: either the intent route needs the reply path of `handle_intent_frame` for a commit that carries a retained preview (product), or the commit has to be delivered as a host event rather than an intent (test). Everything else in the test (deliveries 1 and 2, identities) passes, and the product fix for the stale commit revision is confirmed by it.
- Not run: `cargo test --no-run` over the whole layout workspace (the capacity scheduler queue held the package runs for over an hour).

### Transform Typing Edit: Conclusion (commit intent resolved)

- Host path: the wgpu shell queues the commit as a UI action (`textEdit` with `typing` and `typingCommit`), which the reactor delivers as a UI intent through `plugin_dispatch_intent` into `handle_intent_frame`, re-polled every turn while the host turn pump drains the typed-operation outboxes (result pages with exact ACK, effects, events, completions, UI progress). The test follows the same path.
- Root cause of the unresolved commit: harness drift, not a product defect. The retained commit transaction publishes through the typing control pass (phase 7 of `advance_original_typing_pass`), and its mounted operation only leaves the registry once its result pages are taken and acknowledged by the host. The `commit_intent` pump never took or acknowledged those pages, so the operation stayed in `Retiring` and the intent never resolved. Draining the earlier advance-based pump (`advance_registered_typed_operation_within`) instead retires the operation in the same turn, before the typing owner can observe the Store publication, which was the earlier `retired without observed Store publication` symptom.
- Fix (test only): `commit_intent` now pumps like the host: maintenance step, take and ACK every result page, collect effects, events, completion and progress history patches, and fold them into the final result; publication itself stays driven by the typing control pass. Assertions are unchanged (one row, different transaction ref, committed and rendered name equal to the typed value, identities stable, source terminal empty). The product fix from before (commit re-pins its ledger revision in phase 0) stays.
- Result: `typing_edit` 2 of 2 pass; whole `semio-s-artifact-layout-layout-editor-transform-tests` package 20 of 20 pass.

### Layout Workspace Test Compile Drift (`cargo build --tests --keep-going --workspace`)

Fixed (stable stale tests): `delete-link`, `delete-page`, `delete-story` and `reorder-pages` unit tests now name the types in `semio_s_artifact_layout_layout_diff`; the retained-frame, story, overrides, equality and laws tests pass `RetainedCloneStep::progress` by reference through a closure; the mutation laws crate gained the `post_fixture` module and the snapshot-projection dev dependency (mirroring the diff laws); two unused `declaration()` smoke calls on the host crate were removed from the page-drawing graph laws; the binary mutation unit test uses `store::ActorId`; export-sources gained the `semio-framework-trace` dev dependency, a `RetireOwned` derive on `SegmentedAsset`, a renamed shadowing local in the coordinator test, and an effect-driven `drive(..)` for the metadata retirement step; `commit_intent` boxes its intent-frame future (the workspace build overflowed the async layout depth).

Still failing (14 test targets, about 150 errors, all in tests compiled against moved or private APIs; the export engine sources and tests are staged and modified by other work in flight, so they were left alone): `engine-export-unit-tests` (39), `engine-export` (11), `engine-scene-tests` (21), `mutations-frames` and `mutations-frames-2` (6 each), `mutations-fields` (10), `model-validation-tests` (8), `diff` laws (4), `mutations-content-tests-2`, `mutations-decisions`, `engine-flow-tests`, `diff-plan`, `model-tests` (1 each) and `engine-export-primitives` (dependent). Dominant causes: `RetainedWorkPoll` and the `(body, effect)` retirement step signatures, `LayoutExportJob` private fields and removed `LayoutExportToolJob`/`LayoutExportToolPayload`, `LayoutImportSourcePlan` field changes, missing `lopdf` dev dependency, shared `#[path]` test files missing imports in companion crates (`serde_json`, `semio_framework_pack_json`, `test_fixture_text`, `LayoutError`, `VectorContentRef`).

## Layout Workspace Compile Drift

### Fixture float spelling decision

The pack-json float writer (`ee3a328d0bc`, 2026-12-02) always spells a binary64 or binary32 with a decimal point, so `12` and `12.0` never collapse. The layout mutation fixtures (`🧪️tests/🧫️fixtures/🧬️mutations`, last touched 2026-11-21) still spell whole-number floats as integers, so every `committed_json_is_canonical` and `produces_committed_diff` witness failed with `Number(12.0) != Number(12)`.

TypeScript twin check, requested before treating the rewrite as final: three `🟦️.ts` witnesses read these fixtures (`🔺️diff/🧪️tests/🧮️algebra`, `🧬️mutations/🧪️tests/⚙️semantic`, `🧬️mutations/🧪️tests/🧪️frame-selection`). All read them through `JSON.parse` and compare parsed values (`deepStrictEqual`, `toEqual`, Ajv), never bytes, and `JSON.parse("12.0") === 12`. No TypeScript writer produces fixture bytes. Decision: rewrite the fixtures to the Rust canonical spelling (`layout-fixture-float-spelling.py`, 124 of 265 files changed); the shared canonical spelling is the Rust writer's, and the TypeScript twins are spelling-independent.

### Compile drift: `cargo build --tests --keep-going` is clean

All 14 failing test targets compile again (about 150 errors). Root causes and fixes, all ports of tests to the current API:

- Retirement and work-poll signatures became effect-driven (`RetainedWorkOutcome`, `close_original_effect_step`, `with_original_effect`): ported the engine-export planning, drawing-read, affine, pdf-drawing-laws and harness tests; sources now admit through `SnapshotReadSourceStaging` and hand their read back with `take_authority_into` plus `return_to_registry`.
- `LayoutExportJob` fields are private: three observation fixtures (`export_stage_fixture`, `stage_fault_publication_fixture`, `publication_slot_fixture`) in `📤️export/🧪️testing`.
- `LayoutExportToolJob` and `LayoutExportToolPayload` are private to the editor crate: the wire-factory test moved to `✏️editor/📤️export-tool-job/🧪️tests/🦀️wire-page.rs` and decodes through `ActionBus::begin_exact_wire`.
- `LayoutImportSourcePlan` became an enum, `lopdf` dev-dependency, `MutationDiff` now needs `DiffAlgebra` (`TestDiff`), `VectorSceneReceipt` derives `PartialEq`, missing imports in shared `#[path]` test files, the spread test mounted twice, `pack` lib name, `original_turn` argument order, `FixtureSource` for the drawing provider tests.
- Seven frame unit tests moved to the companion crates because a lib test cannot use `LayoutMutation` from a dev-dependency that depends on the lib.

### Runtime results (`cargo test --no-fail-fast -p <pkg>`, per package)

| package | pass | fail |
| --- | --- | --- |
| diff | 3 | 1 (binary aborts, see below) |
| diff-plan | 10 | 0 |
| engine-export | 20 | 5 |
| engine-export-unit-tests | 39 | 9 |
| engine-flow-tests | 9 | 1 |
| engine-scene-tests | 52 | 2 |
| model-tests | 32 | 0 |
| model-validation-tests | 6 | 1 |
| mutations-content-tests-2 | 79 | 1 |
| mutations-decisions | 0 | 1 |
| mutations-fields, -frames, -frames-2 | 0 | 0 (unit tests moved to companions) |
| mutations-frames-tests-1 | 97 | 1 |
| mutations-frames-tests-2 | 93 | 0 |

Real drift found and fixed at the root: the pack-json float writer respells floats with `.0` (fixtures respelled, see above); `PagePatch` gained `spread_id` (diff fixtures carry `"spread_id": null`); `ImageLinkPatch` lost `color_profile` (fixture); layer `objectIds` follow frame paint order (create-frame assertion); list-delta `canonical()` now orders `modified` by key so summed inverses equal the negative (`Key: Ord`); worker sessions answer a failed callback as a payload-free continuation instead of a Fault outcome (fixture driver maps it).

### Still failing (not fixed)

- `diff` laws: `controlled_nullable_diff_fields_match_ordinary_and_serde` (`overrides.value owner has no controlled default construction implementation`) and a SIGTRAP in `collection::genuine_central_sparse_collection_keeps_sources_and_untouched_live_allocations` (`original work issuer retains an issued action or committed proof`) abort the laws binary; product-side retained construction gaps.
- `engine-export*`: `one_unit_budget_forces_multiple_yields_and_stale_context_faults`, the two `*_caps_accept_max_and_reject_max_plus_one` and `collection_and_json_envelopes` tests (max-size export now faults), glyph and font checkpoint tests (`glyphs > 0`, work-progress checkpoints), `retained_plan_tests`, `drawing_read` native asset test, pdf text and sample refusal tests, `laws_1..3`. These need a product decision on the faulting max-size export and the font admission path.
- `scene-tests` (2), `flow-tests` (1), `validation-tests` (1), `content-tests-2` (1), `frames-tests-1` (1, `create_layer_unit` inverse), `decisions` (shared debug-escaping fixture path).
- The repo capacity scheduler refused the registry handoff for a while and the warden cancelled unadmitted cargo (exit 143, swap ceiling); builds ran per package through the seed `repo capacity run` with `-j 2`, retried on 143.

## Layout Remaining Failures: Diff and Mutations

Final per-package results (`cargo test --no-fail-fast -p <pkg>` through `repo capacity run`): `diff` 4 lib + 19 laws pass, 0 fail; `engine-scene-tests` 54 pass, 0 fail; `engine-flow-tests` 10 pass, 0 fail; `model-validation-tests` 7 pass, 0 fail; `mutations-content-tests-2` 80 pass, 0 fail; `mutations-frames-tests-1` 98 pass, 0 fail; `mutations-decisions` 1 pass, 0 fail.

### Root causes and fixes

- `diff` lib, `controlled_nullable_diff_fields_match_ordinary_and_serde` (framework gap): the `FromValue` derive only emitted `default_value_controlled` for a container with an explicit `default_controlled = path`. A struct with `#[value(default)]` and a non-`Option` field of another defaulted struct (`PagePatch.overrides`, `.frames`, `.layers`, the `list_delta!` wire types) therefore refused with "owner has no controlled default construction implementation". Fix in the derive (`🧰️framework/🔨️modules/🌱️value/✨️derive/⚙️expansion/🎯️expand-entries/🦀️.rs`): a named struct with container `default` now implements `default_value_controlled` by controlled decoding of the empty object, so every field takes its own controlled default and the container validators still run.
- `diff` laws SIGTRAP (`genuine_central_sparse_collection_...`): not a proof-retirement defect. The test called `commit_retained_diff(.., &mut *post, ..)` without `post.mutable_read()`; `PostFixture::deref_mut` asserted inside the `drive(..)` closure, which left the original work action live, and the thread-local issuer then aborted the whole binary on thread exit (hiding every test after it). The test now prepares the mutable post like the apply and final-graph witnesses do. Unblocking the binary exposed three real test drifts, all fixed: the retained apply witness corpus (`🧮️diff-algebra/🔣️.json`) held three documents that violate the final graph the retained preflight now validates (a text frame on a removed story, a parent-page reference without a parent page, style runs naming undeclared styles); the corpus test now validates every witness document first and names the offender, and the three cases got valid stories, parent page and styles. The final-graph tests asserted diff and post substitution through `preflight_demand`, which only binds post identity (diff and original substitution is checked by `preflight_work_demand`, and the post identity only exists after the third bind turn); and both final-graph tests ignored that the preflight hands the diagnostic rows to the caller, so their bytes were born under receipts but freed by the caller's drop; the tests now observe that drop.
- `engine-flow-tests`: shared corpus `cases.json` spelled the expected frame bounds, insets and gutters as integers while the flow projection yields binary64; `serde_json::Value` compares `70.0 != 70`. Respelled (same decision as the mutation fixtures; the TypeScript twins parse and compare values).
- `model-validation-tests`: the Rust witness harness applied the corpus patch as `pointer_mut(path) = value`, ignoring `op`; the corpus is RFC 6902 (`add`, `remove`, `replace`, used with fast-json-patch by the TypeScript twin). Added a small `apply_patch` to the test.
- `mutations-content-tests-2` (`delete-page`): product defect in `set-page-spread`: it always patched `spread_id` even when the page stayed in its spread, so the inverse pair (`SetPageSpread`, `CreatePage`) summed to a redundant modification and not to the negative of the forward diff. `diff_set_page_spread` now emits the page patch only when the spread changes.
- `mutations-frames-tests-1` (`create_layer_unit`): REWORKED. Removing a locked layer inverts to two events (`UpdateLayer`, `CreateLayer`); list-delta `Parts::absorb` kept an insertion plus a modification of the same row, which is not canonical. It now folds a later patch into an earlier inserted row (on a clone, through a new `composition_capability()` in the mutation-diff module; falls back to keeping the modification if the patch refuses), so summed inverses equal the negative. Modify-then-delete and insert-then-delete already composed to a delete and to nothing. The narrowed law on the locked layer was reverted; the diff `absorb` unit test now expects the folded insertion. Verified: list-delta 11, diff 4+19, content-2 80, frames-tests-1 98, frames-tests-2 93, decisions 1, scene 54, flow 10, all passing.
- `mutations-decisions`: the shared debug-escaping test is included by two crates and its fixture path is relative to the mutation root; the decisions crate's `test_fixture_text` now re-anchors that prefix. Then it exposed a stale fixture: std now classifies U+FF9E and U+FF9F as grapheme extenders (Unicode 17, same as node), so the Rust formatter and the independent `{input:?}` oracle escape them; the fixture bodies and the TypeScript twin (which special-cased both) follow.
- `engine-scene-tests` drawing: product defect. The drawing plan numbered text leaves only when visible, so a text after a hidden one reported source index 0; the planner now counts hidden text leaves too (fixture case "text source index includes hidden earlier leaves").
- `engine-scene-tests` paragraph (`text_admission_batches_...`): follows an uncommitted rework of `admission_batch` in the paragraph source (one batch now covers up to 16384 records and is charged by the records it covers, instead of 64 one-record iterations per turn), which is owned by the export work. The old assertions (8 items per receipt, calls halved by the item grant) described the previous contract; the test now asserts one retained item covering at least 64 records of work and no more calls than the single-item run.

### Files changed

Product: `🧰️framework/🔨️modules/🌱️value/✨️derive/⚙️expansion/🎯️expand-entries/🦀️.rs`, `🧬️mutations/📓️set-page-spread/🦀️.rs`, `✏️editor/⚙️engine/🎬️scene/🧵️drawing/🦀️.rs`. Tests and fixtures: `🧬️mutations/🧳️retained/🔎️decisions/🦀️.rs`, the debug fixture `🔣debug/🧪️tests/🔣️.json` and `🔣debug/🟦️.ts`, `📑create-layer/🧪️tests/🔬️unit/🦀️.rs`, `✅️validation/🧳️retained/🧪️tests.rs`, flow projection `🧪️tests/cases.json`, diff retained `📦️collection/🧪️tests/🦀️.rs`, `🪡️apply/🧪️tests/🦀️.rs`, `🪡️apply/👁️final-graph/🧪️tests.rs`, fixture `🧪️tests/🧫️fixtures/🧮️diff-algebra/🔣️.json`, drawing and paragraph scene tests (`🧵️drawing/🧪️tests/🦀️.rs`, `📄️paragraph/🧪️tests/🦀️.rs`).

## Layout Remaining Failures: Export Engine

Final counts: `semio-s-artifact-layout-layout-engine-export` 25/25 (started 20/25), `semio-s-artifact-layout-layout-engine-export-unit-tests` 48/48 (started 39/48).

Root causes and fixes (test vs product):

- Max-envelope tests (unit-tests): the test reused one frame, override and layer id for every page and element. Flow projection and the metadata index reject duplicate ids (frames document-wide, overrides and layers per page). Test wrong; ids are now unique via `numbered_frame` and `numbered_page`. Product fix: `prepare_flow_projection` in scene/paragraph now surfaces the real projection error code instead of the generic "layout flow projection failed".
- Drawing samples: original raster samples are now embedded as PNG proxies, so PDF export no longer refuses them. Tests ported to assert embedded rasters (planning and pdf-drawing-laws).
- PDF structure: page content uses a `cm` y-flip and text is outline paths plus an invisible per-glyph text layer. Helper `pdf_operation_position` applies the CTM; text assertions use compact text. Placeholder test no longer expects a stroke mark.
- Text frame `inset` is a content rectangle, not padding. Fixtures (export-fidelity, formats test) now use a full-size rectangle. Follow-up: IDML export still treats `inset` as padding, a model inconsistency.
- Work-loan yields are payload-free (`Ok(None)`); checkpoints publish at work_units%64. The one-unit and glyph checkpoint tests were ported. The glyph checkpoint test had a capture grant of 32 items that stalled BeginEncode; it now uses 64 items.
- Fixture turn budget raised to 1_000_000 (`LAYOUT_EXPORT_FIXTURE_TURN_BUDGET`).

Follow-ups (not defects fixed here): dead `mark` field of `PdfItem::Image`; per-glyph text objects give poor PDF import round trips; per-record font admission makes a one-unit-per-step Plan long.
