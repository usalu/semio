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
After the open fix these failed in the browser (cache `null`, `sst=-1`). Reproduced with `open-details-diag2.ts` (N formulas in column C; N=6/12 pass, N=15/17 fail) and natively with new tests in `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🪟️details/🧪️tests/🔬️unit/🧱️lazy-and-bounded-laws/🦀️.rs` (fixture `formula_worksheet_snapshot` with `declaration`): `opening_a_cached_value_of_an_edited_sheet_keeps_every_ancestor_row_down_to_its_text`, `a_stale_deep_request_does_not_starve_the_rows_that_lead_to_it`, `the_worksheet_root_window_keeps_its_closed_sheet_data_row_whatever_the_sheet_size`. All three failed before, pass now.

Three causes in the tree window kit / details tree (node ledger of ~101 records per body):
1. Up-front payment: a window was paid for all rows when granted, so the later siblings of a requested chain (sheetData rows 1..N) starved the windows nested in row 0 and the chrome of every enclosing open row (`missing`, 2 records per level). Fix: `TreeWindows::holds_requests_below` - a window with a requested window inside one of its rows is paid row by row (`tree_window_indexed_rows`), later siblings give way.
2. Phantom reservation: the host files a window for an opened but not yet answered container with the whole viewport (`+53` rows, key `...d422f9`); `seated` reserved 54 records for it and the rows in front of it (`declaration`, Item 4, ancestors) could not pay their own chrome. Fixes: `TREE_WINDOW_RESERVABLE_SHARE` (requests may hold back at most half of the ledger) and `reserved_below`/`borrow_below` (the chrome of a row may be paid out of the reservations of the windows requested inside it, since they cannot exist without it).
3. Per-level overhead: every open XML element wrapped its add-section in an extra `-xml-controls` column (one more uncharged record per level); the wrapper carried nothing and is gone (`🧱️xml-tree/🦀️.rs`: the section is the item child directly).

Native results: details crate `--lib` 34 passed, 0 failed (the two foreign schema-spec failures of earlier runs are gone with the foreign edits); `semio-plugin-window-kits-rich --lib` 13 passed. `semio-s-artifact-stdio-xlsx-base --lib` (`d1-native-test.sh`): 47 passed, 3 failed (`closes_mid_reserved_commit`, `conflict_history_edits_end_to_end`, `history_edits_end_to_end`: "registered fixture did not reach its exact terminal-empty witness", the foreign VCS retirement/custody work, not the tree kit; run before the final kit edits, the tree kit is not on that path).

## 3. Shell commands for spawned programs (found while running the journeys)
The same actions-to-commands migration moved `insertSnapshotValue`/`removeSnapshotValue`/... into app commands. `onCommand` (`🔸️command/🟦️.tsx`) now dispatches to `resolveSyncTargetSession()` (the focused spawned program) instead of the base session, with dialog origin and effect owner still captured on the base session like the action funnel does (`isCurrentDialogOrigin` was `false` for the spawned program and silently dropped every document command). Verified: the insert command adds `Scratch` (`open-diag7.ts`).
Driver: `stagedAction` fills the command form (`.<verb>.arg.<key>.input`, execute `command-...-execute`); undo/redo use the keyboard (History verbs are no longer rail rows by the foreign `actionIsPanelEligibleV1`); `commandPanelOpen` checks visibility.

## 4. Foreign breaks met on the way (all fixed forward or waited out)
- wasm of 11:18 failed every open with `VCS retirement exceeds admitted original depth` (the `[DEBUG] stepjob` / retirement/custody work of another agent); the rebuilt 12:28 and later wasm opens fine.
- `semio-s-artifact-puzzle-3d-editor-panels` inherited `semio-ui-contract-values` from the puzzle workspace root that did not declare it: added `[workspace.dependencies.semio-ui-contract-values]` to `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/Cargo.toml`.
- the 13:34 wasm had a broken redo (`[DEBUG] stepjob ... body=resolving`); the 14:07 wasm redoes.

## 5. Browser runs on 6073 (wasm published 14:07, shell sources live)
- `e2e-features.ts en`: 94 PASS, 0 FAIL, exit 0 (`🗑️generated/acceptance/features-en.log`), including `recalc:dependents-shown-before-save`, `details:parts`, `saved:*`, `large-sheet:stays-mounted`, `large-sheet:bottom-row-reachable`.
- `e2e-features.ts de`: 94 PASS, 0 FAIL, exit 0.
- `e2e-journey.ts en`: 44 PASS, 2 FAIL (`reload-reopen:save`, `export-after-close`), exit 1.
- `e2e-journey.ts de`: failed in an earlier run for the same two steps (not rerun after the last driver edit).
Both failures have one cause: after the page reload the kept `Budget.xlsx` opens through a document load that replays 114636 steps and never leaves its last one (`Document load: Loading document: 114635 of 114636`, screenshot `🗑️generated/e2e/journey-en/04-reload-reopen.png`). While it hangs, Save answers `shell.documentTransfer.transfer-busy` / nothing, and the document stays the sync target, so Export after closing every window still exports. The same flow with a small history (`open-diag9.ts`: save, close, reopen, reload, reopen, save, export, close, export) passes, including `no-document` after closing. That is the document load/replay finalisation of the foreign history/retirement runtime; it is outside the tree kit and the shell command bar.

## Files changed
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar/🔶️scope/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar/🔸️command/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🌳️tree/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🪟️details/🧱️xml-tree/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🪟️details/🧪️tests/🔬️unit/🧱️lazy-and-bounded-laws/🦀️.rs`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/Cargo.toml`
- ticket: `e2e-harness.ts`, `e2e-workbook.ts`, `e2e-features.ts`, `e2e-journey.ts`; probes `open-diag.ts`, `open-diag2.ts` ... `open-diag9.ts`, `open-details-diag.ts`, `open-details-diag2.ts`, `open-d1c-probe.ts`; logs in `🗑️generated/open/`, run logs and `status.tsv` in `🗑️generated/acceptance/`.
