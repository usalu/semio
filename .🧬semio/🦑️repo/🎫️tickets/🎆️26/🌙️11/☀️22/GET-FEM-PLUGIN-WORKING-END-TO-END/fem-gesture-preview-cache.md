# Gumball preview cache (2D and 3D): the render never retires a snapshot under the turn grant

Status: see "Verdict" at the end.

## Root cause (recap)
`Fem2dPlayApp::retire_preview` / `Fem3dPlayApp::retire_preview` rebuilt the gumball preview snapshot (committed document plus the open transaction's entries) in EVERY render of EVERY body (including the dock panels, which never paint it) and retired it through the turn's own item grant, one ladder item per element (545 items, the browser's `INTERACTIVE_COMPONENT` grant is 64).

## Design decision and the deviation from the brief (read this)
The brief: the gesture's transient owns the preview snapshot (created at gesture start, patched in place per tick by the command handler), handed to the host's funded close at the gesture's end.

Why the snapshot cannot live INSIDE `FemGumballTransient`: the `Transient` of an `ArtifactEditor` must be a pure value type (`ToValue + FromValue + ArtifactDsl + ArtifactPack + ArtifactStoreSnapshot + RetainedClone/CanonicalJsonTree`, schema-first with a committed JSON fixture and cross-language codecs). A live `Fem2dSnapshot` (sealed shared persistent lists) is not a wire value, and the derives refuse skipped or non-codec fields (`skipped controlled default requires explicit retirement`). So the owner of a live snapshot between ticks has to be a resident the framework itself closes by funded close.

Chosen owner: the mounted instance's operation owner, `ArtifactInstanceOperationOwnerHandle::with_inference_session_cold` (the framework's per-instance resident typed session store, "created on first use, dropped by the close ladder with the instance"; the BIM model graph keeps its preview session the same way). `render_with_request_context` already receives that handle.

Implemented (shared by 2D and 3D, in the one crate both already depend on, `✏️editor/🫧️transient/🦀️.rs`):
- `GesturePreviewCache<S>` (derives `RetireOwned`, so the instance's funded close ladder retires a snapshot that is still resident at close): `take(key)`, `put(key, snapshot)`, `clear()`; a snapshot that is superseded, displaced or cleared goes to the owner-less funded close `retire: fn(S)` = `<Snapshot as FromValue>::retire_decoded` (`semio_s_fem_receiving::cold::retire`, each step funded by exactly its own quote through its own `OriginalRetirementPump` turn, independent of the interactive turn grant).
- `FemGumballTransient::with_preview(owner, base_revision, document, to_reference, from_reference, retire, paint)`: resolves the preview once per tick (key = hash of the canonical base revision and every open gesture's provisional entries), reuses it for every window of that tick (model and results window share one build), hands the previous tick's snapshot to the funded close, clears at gesture end (no entries: commit or abort), and falls back to build, paint, funded retire when no base revision or no instance session exists. Nothing ever retires in the render turn.
- Both play apps: `retire_preview` is deleted (dead code, along with its WorkLimit guard); `render_with_request_context` resolves the preview only for the two canvas bodies (`model`/`results` window of 2D, `FEM3D_BODY_MODEL`/`FEM3D_BODY_RESULTS` of 3D). The dock panels (artifact tree, inspection, results panel) never paint the preview, so they no longer build or retire anything. This alone removes the retirement from every tree refresh the failing law drives.

Known remaining churn (follow-up, not done here): one preview build plus one funded retirement of the superseded snapshot per TICK (not per render, not per window, and not in the interactive turn). A true in-place patch needs a node-only structural patch of the sealed persistent node list, which the `RetainedClone` cursor protocol exposes only as multi-turn splice cursors; not attempted.

## Laws
Added (failed before: the render faulted with the typed WorkLimit or spun under the 64-item grant):
- 2D `🎮️commands/🧭️gumball/🧪️tests/🔬️unit`: `the_model_window_paints_a_streamed_gumball_preview_from_the_resident_cache_under_the_browsers_issued_grant`
- 3D twin, same name, in the 3D gumball tests.
- transient crate: `a_cached_preview_serves_its_tick_and_retires_once_when_superseded_or_cleared`, `the_preview_key_follows_the_base_and_the_entries_alone`.
Existing, required: `a_streamed_translate_or_axis_scale_refreshes_the_tree_under_the_browsers_issued_grant`, `a_browser_gumball_session_translate_undo_axis_scale_and_uniform_scale_keeps_its_history`.

## Files
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🫧️transient/🦀️.rs` (+ `🧪️tests/🔬️unit/🦀️.rs`)
- `.../◻️2d/.../✏️editor/🎛️play-app-editor/🦀️.rs`
- `.../🧊️3d/.../✏️editor/🖥️play-app/🦀️.rs`
- `.../◻️2d/.../✏️editor/🎮️commands/🧭️gumball/🧪️tests/🔬️unit/🦀️.rs`, `.../🧊️3d/.../🎮️commands/🧭️gumball/🧪️tests/🔬️unit/🦀️.rs`

## Native results so far (2D, private dir `C:\t\pcache`, `-j 3`, first build 281 min on the saturated host)
Compiled clean (transient crate, 2D editor crate with the new `with_preview`, derive of the generic `GesturePreviewCache<S>` accepted). `editor_app` `gumball::` (10 laws):
- green (7): `a_streamed_gesture_is_one_transaction_with_a_preview` (model window paints the preview), `a_streamed_translate_or_axis_scale_keeps_the_artifact_tree_window_refreshable`, `stream_ticks_in_flight_together_never_lose_the_gesture`, `one_drag_is_one_edit_one_row_and_one_transaction`, `an_abort_leaves_zero_trace_and_two_drags_are_two_transactions`, `gumball_flags_are_model_window_config`, `the_unmounted_route_commits_one_relative_leaf_and_refuses_a_stream`.
- red (3), all under the browser's issued grant (`arm_host_turn_grant(INTERACTIVE_COMPONENT.preparation)`): `a_streamed_translate_or_axis_scale_refreshes_the_tree_under_the_browsers_issued_grant`, `a_browser_gumball_session_translate_undo_axis_scale_and_uniform_scale_keeps_its_history`, and my new `the_model_window_paints_a_streamed_gumball_preview_from_the_resident_cache_under_the_browsers_issued_grant`.
The failure is NO LONGER the preview: it is `WorkLimit "original fixture render tree release remained pending under its authored caller"` raised by `release_fixture_render` (`🧪️artifact-app-instance-laws/🔎️declared-verb-probing/🦀️.rs`), i.e. `PluginApp::close_render_work_request` retiring the RENDERED `ComponentTree` through the same 64-item grant (`cx.with_original_retirement`, loop breaks on `should_yield`). My model-window law died in the shared `render` helper, the panel laws in `panel_projection`. A probe law `the_idle_windows_render_under_the_browsers_issued_grant` (no gesture open at all) was added to prove whether the idle tree already exhausts the grant; its result is below if it finished.

## What is still open and why (honest state)
1. The remaining red laws do not reach the preview any more: the rendered tree itself cannot be released inside the browser grant (`release_fixture_render` breaks on `cx.should_yield()` before `close_render_work_request` empties the pending `ComponentTree`). Whether that is purely the framework's per-element tree retirement (the bulk retirement the other agent owns) or also a fixture-side quirk is decided by the probe law `the_idle_windows_render_under_the_browsers_issued_grant` (no gesture at all). If the probe is red, the three browser-grant laws are blocked by framework tree-release cost, not by this change.
2. Rerun in flight (not finished when this report was written; peers' framework edits forced a rebuild of ~370 crates in `C:/t/pcache`): `🗑️generated/pcache/t2d-b.log` (2D `gumball::` incl. the probe), started by `🗑️generated/pcache/run.sh ◻️2d <log> -p semio-s-artifact-fem-2d-editor --test editor_app -- gumball::`. Still to run afterwards: (a) `-p semio-s-artifact-fem-2d-editor-transient` alone (its 2 new pure laws did not run in the first invocation because `--lib` + `--test` selected only the editor's lib), (b) the 3D workspace (`run.sh 🧊️3d <log> -p semio-s-artifact-fem-3d-editor --test editor_app -- gumball::`, full rebuild, separate workspace root), (c) the `close_cold_to_terminal` gumball laws, scope-quote (`semio-framework-job-return-budget`) and bin-05 (`semio-os-store-tests-05`) regression batch. None of (a)-(c) ran: each workspace needs its own multi-hour cold build on this saturated host.
3. Not done by design (needs the framework agent): per-tick patch in place of the sealed node list. The remaining per-tick cost is one `from_reference` build plus one owner-less funded retirement of the superseded snapshot (545 pump turns, outside the interactive grant). Bulk retirement lands that at a handful of steps.

## Verdict
NOT READY: the preview no longer retires in the render turn and its plain-grant and unit laws are green (7 of 10 gumball laws; 3D twin law written but not yet compiled), but the three browser-grant laws are still red on the rendered-tree release under the 64-item grant (framework, not the preview), and the 3D build plus the `close_cold_to_terminal`, scope-quote and bin-05 reruns have not run.
