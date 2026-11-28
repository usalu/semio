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
