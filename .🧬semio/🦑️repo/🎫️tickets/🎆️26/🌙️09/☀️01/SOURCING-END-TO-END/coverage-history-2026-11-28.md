# History journey coverage, 2026-11-28

Scope: `journey-history.ts` (the only file owned). `journey-kit.ts` was not changed.
Run: `JOURNEY=history bun journey-history.ts en|de`. Logs: `🗑️generated/cov-hist-*.log` (`cov-hist-final-en.log`, `cov-hist-final-de.log`).

## Result
- en: 30 of 30 steps PASS (`cov-hist-final-en.log`).
- de: 30 of 30 steps PASS. The full run had 29 PASS. The one FAIL ("a second browser context ...") was an actor zero-progress fault while another build and journey ran on the same host. It passed when rerun alone.
- Earlier de full runs lost the browser mid-run (Chromium closed under host load). The cut-off steps were rerun in subsets and all passed.

## Step changes
- Row 102 (H8, viewer history filter): the viewer step now runs the filter round trip. Without mutations hides the mutation rows, only mutations hides the others, and all shows both.
- Row 101 (new step): "viewer exports the same archive that carries the curated rows". The export goes through the viewer Actions menu. It asserts the `curation-<ts>.semio-archive` name, the `SEM` magic, both object ids in the bytes and the "Exported" notice.
- Row 78 (H21, Use Selection): now asserts the reference chip of the history editor.
  - It starts at the mutation's own object and Accept is disabled.
  - After a pool row is selected and Use selection is pressed, the chip shows the selected row and Accept is enabled.
  - This replaces the old body-text check, which was always true.
- Rows 87 and 88 (H28, cancel replay and rerun): now mandatory.
  - A MutationObserver clicks Cancel replay in the same task in which it appears.
  - The step asserts the "Replay cancelled" notice, Replay again enabled, Cancel gone and the curated count unchanged.
  - It then reruns, waits until the replay is finished, and finalizes with Overwrite. The count must be 3.
  - If the replay finishes before the cancel lands, the step retries up to 5 times. It fails if the cancel never lands.
  - The seed is 8 extra mutations after the edited one, so the replay is long enough to cancel.
- Row 86 (new step): "history edit exit after a finished replay restores the unedited document". It checks the edit is shown after replay, then Exit closes the session and the count returns to 1.
- Row 155 and H27: after Escape the finish dialog is closed and `document.activeElement.id` must be `shell.time-travel.finalize`. It passes.

## Product fix
- In de, the history-editor reference chip showed the English document name ("KVH C24 100×200") instead of the German catalogue name. The sourcing editor did not implement `ArtifactEditor::entity_label`.
- Fix: `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️sourcing-app/🦀️.rs` now returns `LocalizedLabel::native(en, de)` from `catalog_kind_name`.
- Unit test: `reference_chip_label_is_the_localized_catalogue_name` in `.../✏️editor/🧪️tests/🧬️app/🦀️.rs`.
- Wasm: `NATIVE=1 sh rebuild-sourcing-retry.sh semio-hub-sourcing-component 2` built and staged the sourcing hub component. The beams/slabs/windows staging in that script failed (missing wasm). The de use-selection step passed on the rebuilt module.

## Open
- Unit test status: see the end of this file.
- Viewer Copy (row 100 / the Copy part of row 102) is not asserted.
  - The system clipboard stays empty in both roles, so the clipboard is internal.
  - Clicking a row in the viewer logs a fault: `dropped action "selectRow" ... window kind framework.window.table`. `TableWindowKit::window_kind()` declares no actions while the renderer dispatches `selectRow`. This belongs with the surfaces owner (rows 100 and 153).
  - Switching from the viewer back to the editor fails with `original-turn.semantic UnsupportedOwner: registered reserved viewer route lacks its original producer`, so a copy in the viewer cannot be pasted in the editor.
- After Cancel replay and Replay again, the curated table shows the unedited count even though the replay is "Ready to finalize". Finalize then commits the edit. Plain accept shows the edit during review. This is a preview inconsistency in the time-travel reprojection resume path (`cancel_reprojection_turns` / `resume_reprojection_turns`). It was not fixed here. The journey asserts the committed result.
- One observed fault: a cancel during a long replay once produced `original-turn.native-return-refused ... original interaction receipt exceeds its caller grant`. It happened once and was not reproduced.
- Probes left in the ticket folder: `probe-history-edit.ts`, `probe-history-viewer.ts`.

## Unit test status
`reference_chip_label_is_the_localized_catalogue_name` has not run to a verdict.
- Attempt 1 failed to compile `semio-s-artifact-sourcing-curation-inferences` because of a peer's missing `world3d_selection_json_with_hovered_ids` export. That export has since been added.
- Attempts 2 and 3 (`repo cargo ... test -j 2 --lib reference_chip_label`, logs `cov-hist-unit2.log` and `cov-hist-unit3.log`) were cancelled by the host memory warden at critically low memory.
- It needs a rerun when the host is calm.
- The behaviour is verified end to end instead: the de "use selection" step asserts the German chip name on the rebuilt wasm.

## Regression after the other agent's rebuild
My final runs (`cov-hist-final-en.log` 30 of 30, de 29 of 30 plus the isolated rerun) ran on the staged build that included my chip fix, before the other agent's rebuild.
- The later `all-journeys/history.txt` shows `menu item undo/redo/checkoutCheckpoint/switchAlternative/exportArtifactDocument/importArtifactDocument not visible` in both languages. Save File and Open File time out waiting for a download.
- I confirmed it with a probe on the current 6081. No window's Actions menu lists undo, redo, checkout, switch alternative, export document or import document any more. Each window offers only setGridInstanceDisplay, copy, cut, paste, clearSelection, selectAll, setSelectionMode, setInteractionGranularity, saveArtifactFile and openArtifactFile. A new per-window "Utilities" bar (`framework.window.<w>.utilityBar`, showing Select / Lasso Select) is present.
- The manifest still declares these actions (`exportArtifactDocument` appears in the served descriptor), so they are declared but no longer rendered in any menu.
- This is a product change outside `journey-history.ts` that I did not make or investigate further. The history journey needs the menu location of those actions to be restored, or `menu()` retargeted to wherever they now live.
- The viewer filter step ("viewer role opens ... and filters them") still passes on the current build.
