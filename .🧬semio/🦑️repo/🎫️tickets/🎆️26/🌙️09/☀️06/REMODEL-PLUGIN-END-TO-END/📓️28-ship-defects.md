# 28 ship defects: QA of the build at 127.0.0.1:51801

`A` = `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any`. Probe scripts and logs: `🗑️generated/28/defects/`.

## 1. Plugin stops on the second Exclude / Include

Cause: a second toggle emitted `delete-asset` + `create-asset`. The store admits a gesture for the sum of the declared inverse rows of its mutations. `delete-asset`, `create-asset` and `remove-content` declared nothing, so one row each, but their inverses yield a rebind plus one `append-content` per 16 content leaves (`delete-asset` of a one-leaf text: 2 rows). The store then refused the publication with `mutation.too-large`.

Fix
- `x-semio-inverse-rows` in the three leaf payload schemas, from the content bounds: `delete-asset` 513, `create-asset` 514, `remove-content` 1026.
- `🎮️commands/🖼️photos`: one edit per toggle (an upsert, or a delete when nothing stays excluded).

Other small assets: dense and sparse colours, motion paths and lens estimates are written with `append-content` + `commit-reconstruction` (one inverse row each). Region, placement and parameters are single-row mutations. Nothing else in the editor calls `create-asset` or `delete-asset`.

## 2. Undo during a delete preview

Not reproduced. On :51801 Delete, Cmd+Z gave "Aborted, nothing was changed", the run ended and the model stayed (hand-made probe, and the exact QA step `mesh-delete-preview-undo` passed). The QA screenshot `new-c/shots/10-...png` also shows the model still there with the faces selected; the failing check was the pixel area of the view. No source change. Added a regression test through the reserved `undo` route.

## 3. Measure gives nothing

Cause: the web shell tree `~/.rb/pg`, which the served site is built from, had no tool picking in `World3dHost` (R and L have it). The plugin asks for `toolPick`; the shell ignored it, so no click ever sent `worldToolPick`. The same broke "Set scale", "Set ground" and "Set origin" picks.

Fix (P only): ported `🎯️tool-pick`, its hook, the pointer wiring, the selection type, the tests and the fixture from R. A WEB rebuild is needed. Not seen in a browser.

## 4. Propose region on an imported model

The rule was already right (`mesh or sparse cloud`, proposal from mesh corners). The Align tab shows its previous render for about a second when it is opened, here the one from before the import; the QA step reads the button at once. Measured: disabled at open, enabled on the next read about 3 s later, and still enabled after reopening. The message for a truly empty document now says that a mesh or a point cloud is needed (it said "point cloud"). The crop itself was not run to the end in the browser (the headless browser closed twice under load).

## 5. Names and German

- Media list rows show the file name from the frame record, else `Photo 3` / `Foto 3`. L had gained its own file-name lookup meanwhile; only its fallback to the id was replaced.
- Parameters group `ERWEITERT: MESH` is now `NETZ`; command name `Netz-Parameter festlegen`.

## Tests

- Fixture `A/✏️editor/🧫️fixtures/🖼️photo-list`; independent check `🧪️tests/🖼️photo-list/🟦️.ts` (d3-array set operations): 1 passed.
- Rust, in `A/✏️editor/🧪️tests/🔬️unit`: `photos_toggle_repeatedly_and_are_listed_by_file_name`, `a_photo_without_a_file_name_is_numbered`, `undo_cancels_a_pending_mesh_edit_and_keeps_the_document`, `a_region_is_proposed_for_a_model_without_a_point_cloud`.
- Web (P): tool-pick, engagement-schema, marquee-frame, marquee-abort, multi-touch: 48 passed. `👆️engagement-pointer`: 2 drag-axis cases fail in P (3 failed with the claim hunk removed, so not caused by it).

The 4 Rust tests pass on R (`4 passed; 0 failed`, `--test editor`, release). None was run against the unfixed source: the crash was observed by QA and follows from the row arithmetic above, and reverting R during a running component build was not safe. The derive laws of the mutation crates were not run.

## The editor test target of R does not compile as it stands

7 errors in code older than this work: the Model window tests use `semio_plugin::tool_run_scene_surface`, `inject_tool_run_trace_lane_into` and `TOOL_RUN_TRACE_LANE_TEXT_BYTES`, which the crate root does not export, and `sent_edit_and_checkpoint_events_reopen_cold` calls `artifact_app_laws::assert_sent_events_reopen_cold`, which exists nowhere. For the run these two were cut out of R and restored byte for byte afterwards.

## 6. Release blocker: a finalized mesh edit changed nothing

Cause: the mesh edit job packed all its provisional ops into one tick. Above `TOOL_RUN_TICK_BYTES_MAX` (256 KiB) `encode` failed and `tick.encode().ok()` dropped the tick without a word, so Finalize published nothing and said "Finalized". It depends on the size of the edited result, not on the reconstruction: on :51810 an imported 66248-triangle OBJ lost a simplify to 30000 and kept one to 10000.

Fix: the mesh edit job sends a preview from 64 KiB of pending bytes and faults if a tick cannot be encoded; the reconstruction job faults likewise; `ToolRunTickWriter::append_op` refuses an op the tick cannot carry (`toolRun.limit.tickBytes`); a finalize of a mutating run that published nothing ends "aborted". The coordinator confirmed candidate 7 in the browser (30000, 22702, 24427 triangles, also after reload).

Frames window: the canvas now frames the picture or the sheet at any size. COLMAP names video pictures `<video>-0001.jpg`. Saved documents (P): unnamed documents under 4 KiB are not listed, each row shows its size; a photo count or preview is not known to the shell.

## 7. Stale Results panel after a finalize

A panel hidden while the document changed kept its old body and showed it on opening until the refetch arrived. Measured on :51807: old triangle count at once, new one 4 s later, correct after reopening. All hidden panels behave so (the Align panel in item 4 too). Fix in P (and L): a panel made stale while hidden shows the pending body until the new one arrives. 2 vitest (`🙈️held-panels`) pass; not seen in a browser.

## State of the native tests

- The photo toggle, photo name, undo and region tests pass, also in the binary built with the blocker fix.
- `a_large_mesh_edit_is_stored_and_an_empty_one_is_not_reported_as_finalized` FAILED in that binary: state "finalized", 66248 -> 66248, while the same edit works in the browser. The reason is not established. Likely the test: it stopped pumping at the first "finalized" and read the snapshot; it now also drains the pending operations (`settle`). Not compiled or run since (disk; `~/.rb/t/speed` is deleted).
- Never run: the reconstruction-edit-export test, the COLMAP name test, the framing test, the tick writer test.
- R's editor test target still has the 7 older compile errors; `🚪️io/🧪️tests/🛰️hubs` has 3 more in the artifact lib test.

## 8. "remodeling-model-window-kind-required" from the Frames window

Sender: the canvas host of the Frames window publishes `setCamera` (after the fit added above, and after zoom or pan), because the app declares that action for every window; the plugin accepted it from the Model window only. The shell has no generic way to tell the two windows apart, so the fix is in the plugin (R and L, `🚧️retained-commands`): a Frames camera is accepted and nothing is stored; the view stays in the window. Not compiled, no unit test; needs the component build.

Checked in the browser on :51813 (before this fix): wheel zoom and middle-drag pan change the picture, the Frame slider under Window Options switches photos, and the zoomed and panned view stays after switching. The console still shows the refusal there.
