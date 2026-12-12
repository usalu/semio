# Journey rows for generation3d end-to-end function

## Files changed
- `✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧮️matrix/🔣️.json`: 5 new rows `evaluate-mesh-workbench`, `evaluate-box-fillet`, `edit`, `undo-redo`, `export`.
- `.../🧊️generation3d/🔣️.json`: 5 new journeys with `touches`.
- `.../🧪️tests/{🧊️evaluate-mesh-workbench,📐️evaluate-box-fillet,✏️edit,↩️undo-redo,📤️export}/🟦️.ts`: test files mirroring the existing ones.
- Matrix schema `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🧬️schema/🔣️.json`: new step `download` (`target`, `key`, `extension`, optional `minBytes`) and policy `downloadMs`.
- Matrix runner `.../🧮️matrix/🟦️.ts`: `MatrixPageV1.download`, `MatrixDownloadV1`, Playwright implementation, `runStep` branch; text `step.download` in `📖️texts/🔣️.json` (en+de).
- Matrix tests `.../🧮️matrix/🧪️tests/🟦️.ts`: download schema admission and refusals, pass and fail rows (24 tests pass via `repo test-file`).
- Ticket scripts: `🧮️generate-journey-rows.py` (generates rows, journeys, test files), `🧪️validate-matrix.mjs` (Ajv validation: matrix valid, journeys equal rows, files exist; passed).

## Row design (all ids from Rust source)
- Example: combobox `playground.navbar.fixture`, option `g3d-examples:examples[mesh-workbench|box-fillet-preview].label`.
- Node rows: Artifact panel tab `framework.panel.artifact` (`ui:ui.panel.artifact`), treeitems keyed `n:<widgetId>` (`GraphTargetKind::Node` prefix); status is the row description, matched with name contains `g3d-terms:status_ok`. "None queued/computing/error/blocked" is `visible:false` on treeitems whose name contains the matching `status_*` label.
- Viewport: role `application`, name `g3d-terms:preview_canvas` (SurfaceAccessibilityShell).
- Edit: select `n:amount`, Inspection tab, slider thumb `g3d-terms:value_field`, ArrowRight once: 0.1 -> 0.11 (`aria-valuenow`).
- Undo/redo: History tab `framework.panel.history`, buttons `framework.history.undo.run` / `.redo.run`, back to Inspection and expect 0.1 then 0.11.
- Export: key `ControlOrMeta+Shift+E` on the viewport (keybinding `mod+shift+e` -> exportDocument, default format stl); new `download` step expects `.stl` of at least 1000 bytes.

## Open uncertainties (only the live app can tell)
1. Treeitem accessible name includes the description (status) text, so `exact:false` name match works; also that DOM key/id of rows is the authored `n:<id>`.
2. Whether clicking an already-selected panel tab (artifact, inspection, history) keeps it open, and that Artifact and Inspection tabs live in different docks so both stay visible; History vs Inspection tab may share a dock (rows re-click tabs anyway).
3. Slider thumb accessible name equals `value_field` ("Value"/"Wert") and is unique; one ArrowRight commits exactly one history entry (undo then gives 0.1); selection survives undo/redo.
4. `exportDocument` via keybinding runs without the staged argument form (format default stl) and the shell offers the download; `ControlOrMeta` resolves like the app's `mod`. If the keybinding opens the staged form, replace with palette steps.
5. Evaluation within the 30 s step budget; post-edit "Evaluated" can be observed before the re-evaluation starts (weak re-eval proof); the export row proves non-empty geometry.
6. The `edit` row uses 31 of the 32 allowed steps.
7. The repo test runner read a stale tree for a bun validation script, so suite/matrix validation was done with Ajv directly (`node`), not through `readJourneySuiteV1`/label admission; all label keys were checked by reading the catalogues (status_*, preview_canvas, value_field, ui.panel.artifact/history).
8. Journeys were not run (as instructed).
