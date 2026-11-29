# Process 3D clipboard (copy, cut, paste of steps)

## Design
- Framework: `ArtifactEditor` gained two defaulted hooks, `paste_emit` and `cut_emit`, which see the config lane and return a full `Emit`. Defaults delegate to `paste_operations` / `cut_operations`, so every other editor is unchanged. `EditorClipboardWork::emit` (`plugin/declaration/clipboard`) now calls them, because the replay cursor is config state and `paste_operations` cannot see it.
- Process 3D declares `clipboard_media_type` = Computation x Procedure and implements `copy_fragment`, `cut_operations`, `cut_emit`, `paste_emit` (`editor-impl`).
- Fragment: schema `process.3d.clipboard.v1` (constant `PROCESS3D_CLIPBOARD_SCHEMA` in the process3d schema crate); `dsl_text` is the JSON array of the copied `ProcessStep`s in document order. Only selected ids that are steps are copied (stock, machine and face ids are ignored); nothing selected gives `EmptySelection`.
- Paste: one `CreateStep` per copied step at the replay cursor (end when unset) under fresh distinct ids (`next_step_id_among`, shared with `next_step_id`), all parameters identical; a set cursor moves past the pasted steps. All mutations of one paste are one batch, so one history entry. Foreign schema gives `IncompatibleMediaType`, malformed JSON gives `ParseFailed`, a display-only mesh stock refuses.
- Cut: one `DeleteStep` per selected step in one batch plus the cursor pulled back by the removed steps before it. Cut then paste moves steps.

## Changed files
- `framework/.../plugin/declaration/surface/artifact-editor-trait` (hooks), `.../declaration/clipboard` (emit).
- process3d `schema` (`next_step_id_among`, schema constant), `editor/commands/step` (`clipboard` module), `editor/editor-impl` (hooks).
- Tests: `editor/tests/unit/clipboard` (module registered in `tests/unit`).

## Native laws (tests/unit/clipboard)
media type declared; empty selection; copy+paste adds n identical steps with fresh ids and moves the cursor; cut+paste moves; paste and cut each undo exactly (inverse batch restores the document); foreign or malformed fragments refused.

## Evidence
See result section below.

### Status (not yet verified)
The code is written but NOT yet compiled or run: `repo capacity run` has starved for over 50 minutes (7000 MB never reachable beside other apps; requested 3600 MB afterwards, still queued behind other agents). A background runner is still waiting: `clipboard-run.sh clipboard_laws` (cargo test -p semio-s-artifact-process-process3d-editor --lib clipboard_laws). Result lands in `🗑️generated/clipboard.done` (exit code) and `🗑️generated/clipboard-out<N>.txt`. Expect possible small compile fixes (e.g. `Process3dConfig` Default, `ColdMutation::inverse` import, `ClipboardFragment.media_type` type identity with `semio_plugin::MediaType`).

### Follow-up after the browser run (b2000)
- Native run: with 3600 MB the lib-test `rustc` was SIGTERMed by the memory guard twice (all ~740 dependency crates compiled, so the non-test code type-checks; the wasm build confirms it). Re-queued at `--memory=7000` (`CLIP_MEM=7000 clipboard-run.sh clipboard_laws`), waiting for admission for 50+ minutes (3 GB spare at best). Result will appear in `🗑️generated/clipboard.done` / `clipboard-out1.txt`.
- Added an end-to-end native test `the_paste_action_publishes_the_pasted_steps` (drives the real reserved `paste` action through the mounted app and asserts the snapshot grows).
- Browser diagnosis (static; shell side is generic and works for other editors): Paste dispatched (form opened and submitted) but added nothing, which means the paste request carried no fragment (`clipboard.paste.empty`), i.e. Copy wrote nothing: `copy_fragment` read only `selection("geometry")`; a tree-row pick can land outside that domain. Fix: `process3d_selected_ids` falls back to `leftover_selected_ids()` (puzzle does the same across domains). B3's `h.steps() == null` is most likely fallout of B2's left-open Paste dialog.
- This is a Rust change: `🗑️generated/rebuild-request-clipboard.txt` written; hub rebuild + history rerun NOT done.

### Live diagnosis (built-in browser on 6022) and fix
- Copy and Paste work end to end: selecting "Cut Lap Joint", Copy, Paste… Execute took the readout from 4/4 to 5/5 Steps. But the Workpiece readout then reads "5/5 Steps · Preview failed" (no volume), because the pasted step duplicates its source exactly (coincident cut). The scenario's `h.steps()` needs the "N/N Steps · V m³" text, so B2 timed out and B3 found `h.steps()` null. (The empty-selection fallback was harmless but not the cause.)
- Fix: `paste_emit` takes the `PastePlacement` and offsets a pasted step's pose by 0.02 m along x per occupied copy (never coincident with an identical measure), or moves it onto `placement.position` when given. Cut+Paste into the vacated slot stays unshifted. Laws updated (`moved_back`, `paste_honours_the_placement_position_and_never_coincides`).
- Not proven live: that a 2 cm shift previews successfully (UI became unresponsive under memory pressure afterwards).
- Native run: the previous run died on an unrelated compile error in `semio-s-artifact-stdio-binary-mutations` ("queries overflow the depth limit" in the framework reactor `handle_action`), not in this work; re-queued at 7000 MB, still waiting for admission.
- Rebuild request: `🗑️generated/rebuild-request-clipboard2.txt`.
