# Open regression at `open:formulas` (6073) and the Details-tree follow-up

## 1. Root cause of `open:formulas` (`windows=0`, no notice)
Not the guest/job runtime, not plugin activation, not a stale wasm. The shell and the wasm are consistent with each other; the **E2E driver looked for Open File where the foreign actions-to-commands migration no longer puts it**.

- Another agent is migrating window verbs from `ActionDefinition` to `CommandDefinition`: `mount_natural_file_actions` became `mount_natural_file_commands` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs`), so the published stdio-office descriptor declares `openArtifactFile`/`saveArtifactFile`/`exportArtifactDocument` and the `setSnapshotValue`... family only under `commands` (category `transfer` / `document`), no longer under `actions` (verified in `🔣️.json`: `apps[16].actions` has no transfer verb, `apps[16].commands` has all four).
- The shell resolves the footer Command panel (`resolveCommands`, `🏛️ShellHost/🔎️command-bar/🔶️scope/🟦️.tsx`) against the **base session** app (`session?.app`). In the S shell the base session is Space/Home; the spawned XLSX editor is a *focused program*, so its commands never reached the footer (categories seen: layout, app, appearance, language, general, artifact; no `transfer`). Everything else in the shell (Actions rail, Display menu, chord loop) is already taken against `focusedApp`.
- `onCommand` (`🔸️command/🟦️.tsx`) additionally returned early on `!session` / `ownerPluginId !== session.pluginId` before it could run the shell-owned document transfer (`performShellOwnedTransferV1`), so even a visible Open File row in a spawned editor could not run.
- The harness (`e2e-harness.ts`: `railHas`, `clickAction`) only knew the rail (`[data-slot="window-action-pane"] [id="action.openArtifactFile"]`). `railHas` was false even after the editor bootstrap, `clickAction` silently clicked nothing, so no file chooser, no window, no notice, timeout. The "Files on this device" frame in the old probe was just the Artifact panel behind it.

### Fix
Product (foreign in-progress edit fixed forward, its intent kept: transfer verbs live in the footer command bar and run in the shell):
- `🏛️ShellHost/🔎️command-bar/🔶️scope/🟦️.tsx`: `resolveCommands(osCommands, focusedPluginManifest, focusedApp, focusedModeId, ...)` and the viewer filter use the focused program (spawned editor when a foreign program owns the canvas, else the session); the unused `activePluginManifest` is gone.
- `🏛️ShellHost/🔎️command-bar/🔸️command/🟦️.tsx`: the shell-owned transfer (`performShellOwnedTransferV1`: Open/Save File, Export/Import Document) runs before the session/owner check, since the shell performs it and needs no program round trip.

Driver: `e2e-harness.ts` gained `findCommand`/`commandRow`/`closeCommandPanel`; `railHas` and `clickAction` try the Actions rail first, then the footer command panel (rows `command.<owner address>.<id>`, category tabs `command.category.*`). Locale independent (ids only). `details-open-probe.ts` now prints `NOTICES ["shell.documentTransfer.file-opened|Opened “Formulas.xlsx”."]` and two new windows.

Result before any wasm change: `e2e-features.ts en` passed `open:formulas` (`windows=2`) and the following 50 steps.

## 2. Details tree (`recalc:dependents-shown-before-save`, `details:parts`, `saved:*`, undo/redo caches)
After the open fix these failed in the browser (cache `null`, `sst=-1`). Reproduced with `open-details-diag2.ts` (N formulas in column C; N=6/12 pass, N=15/17 fail reproducibly) and, natively, with the new test `opening_a_cached_value_of_an_edited_sheet_keeps_every_ancestor_row_down_to_its_text` (`✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🪟️details/🧪️tests/🔬️unit/🧱️lazy-and-bounded-laws/🦀️.rs`, new fixture `formula_worksheet_snapshot`) plus `the_worksheet_root_window_keeps_its_closed_sheet_data_row_whatever_the_sheet_size`.

Cause (tree window kit, node ledger): a window is paid for all its rows up front (`sliced_capped` debits `len`). Opening the chain xmlParts > part > document > worksheet > sheetData > row > cell > v, the host files windows for every level, among them all rows of `sheetData` (up to 20) although only row 0 carries the chain. Those later rows were already paid, so the windows below row 0 and the uncharged chrome of every enclosing open row (`missing`, 2 records per level) ran out of ledger. The kit's rule "nested windows give way" then dropped the deepest rows (the text node, then `v`), the host saw no row to expand, `partIndex`/`cachedValue` read `null`/`-1`, and the broken state stuck because the unanswered container teaches no capacity (`short` needs `length > 0`).

Fix (`🪟️window-kits/🌳️tree/🦀️.rs`): `TreeWindows::holds_requests_below`; a window that has a requested window inside one of its rows is now paid **row by row** (`tree_window_indexed_rows`: the run is handed back at the start, each row `grant(1)`s its own node, honouring the dues held for enclosing rows, and a shortfall of its chrome is never taken from rows that were not paid). The later siblings of a requested chain give way to the windows nested before them; the chain is never starved by rows nobody looks at. Windows with no request below keep the old up-front accounting (byte-identical behaviour for flat bodies).

Native results: details crate `--lib` 41 passed, 2 failed (the two known foreign schema-spec failures `every_spec_has_a_fixture_case_and_the_opaque_exceptions_are_still_opaque`, `every_spec_path_exists_in_the_artifact_snapshot_schema`); `semio-plugin-window-kits-rich --lib` 13 passed. The new test failed before the change (ancestors dropped) and passes after.

## 3. Browser runs
See the end of this file (appended after the runs).

## Files changed
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar/🔶️scope/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar/🔸️command/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🌳️tree/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🪟️details/🧪️tests/🔬️unit/🧱️lazy-and-bounded-laws/🦀️.rs`
- ticket: `e2e-harness.ts`, `open-diag.ts`, `open-diag2.ts`, `open-diag3.ts`, `open-diag4.ts`, `open-diag5.ts`, `open-details-diag.ts`, `open-details-diag2.ts`, `open-d1c-probe.ts` (probes); logs in `🗑️generated/open/`.
