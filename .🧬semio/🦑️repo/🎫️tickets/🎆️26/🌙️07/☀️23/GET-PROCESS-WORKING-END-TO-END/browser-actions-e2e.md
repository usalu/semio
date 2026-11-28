# Browser actions e2e: panels and docs scenarios (2026-11-28)

Hub wasm ac35657e (receipt 03:08). Real app at 6022, headless Firefox BiDi.

| scenario | tag | exit | run.passed | steps |
|---|---|---|---|---|
| process-actions-panels.json | w-panels (9535) | 0 | true | 13/13 |
| process-actions-docs.json | w2-docs (9536) | 0 | true | 25/25 |

Reports: `🗑️generated/w-panels-report.json`, `🗑️generated/w2-docs-report.json`, status in `w-actions-status.txt`, `w2-actions-status.txt`.

## Root causes of the r1 failures (all test-side, no product bug found)
- Catalogue (P4): capabilities of installed extension machines (Chop Saw, Diamond Saw, Waterjet) sit in collapsed METAL/CONCRETE/ROBOTIC sections of the Catalogue panel; they are present after expanding (aria-expanded on the tree-section-row). The scenario now expands the sections, then asserts the exact rows "Chop Saw — Chop", "Waterjet — Jet Cut", "Diamond Saw — Crosscut". After removal the Waterjet row is asserted gone and the others kept.
- Context menu (P7/P8): menu item text is "1\nRemove Machine"; matcher strips the leading count and uses startsWith('Remove'). Real right-click and pointer click kept.
- `h.form()` toggled an open arg form closed: now idempotent (`formOpen`, headings are upper-cased label without the ellipsis).
- D2 "workshop lost machines" was a toggle artefact: `h.click('Workshop')` closed an already open panel. New `h.panel(name)` uses `aria-pressed`. After Set Stock the Workshop lists all 11 demo machines (asserted exactly). No setStock bug.
- Docs D5-D21: the harness runs a step's js before its `until`, so assertions ran against the previous document. The generator now polls inside the js (`settle(...)`, timeout 430 s) and asserts afterwards.

## Evidence highlights
- Set Stock: Cylinder 0.2827, Sphere 0.5236, Box 1.0 m3, 0 steps, old steps gone.
- Examples: Drilled Plate (Plate, 4 steps, 0.0192), Timber (4 steps, 0.1740), Concrete Forest (7 steps, 14.0896), navbar Demo/Concrete Forest, No example gives the empty default document (stock "Stock", 0 steps, 1.0 m3), then Demo loads again.

## Files changed
`actions-preload.js` (formOpen, form, panel), `gen-actions-panels.py`, `gen-actions-docs.py`; JSON regenerated. Not touched: `gen-actions-place.py`.

## Reproduce
`cd $T && V=w PAIRS="panels:9535 docs:9536" ./run-actions.sh; cat 🗑️generated/w-actions-status.txt`

# Assignment 2 (2026-11-28): steps, latency, transfer, viewer

## steps scenario (`gen-actions-steps.py`, run x-steps on 9541): exit 0, run.passed true, 41 steps incl. 2 observations
| feature | step | assertion | result |
|---|---|---|---|
| stepper Decrease/Increase (real pointer) | A2/A3 | 4/4 -> 3/4 -> 4/4 | pass |
| keys `[` / `]` | K1-K4 | after a real canvas click, `[` gives 3/4 (252 ms), `]` gives 4/4 | pass (earlier failure was the scenario: k was already 3 after an Undo, see below) |
| Add Step, Undo, Redo | A4-A7 | n 5, volume 0.1715; undo n 4 vol 0.174; redo n 5 | pass |
| eye toggle (setStepEnabled) | A9/A10 | vol 0.1788 then 0.174 | pass |
| row context menu Remove, Remove Selected Step | A11, A13-A15 | n 3, row gone; Undo restores row | pass |
| Inspection edit Width, Label, Move Later/Earlier | A16-A22 | vol 0.1772, row renamed, order changes and returns | pass |
| Delete key (viewport focused), Meta+z, Meta+Shift+z | A28-A34 | n 3; undo n 4; redo n 3 | pass |
| Escape | A35/A36 | app alive, document unchanged | pass |
| observation O1/O2 | end | Delete with focus left on the clicked tree row button: n stays 3 (no removal), key target BUTTON | recorded, not asserted |

Findings:
- Scenario bugs fixed: row labels read "Insert Dowel pending" (`rowStart`/`rowLabels` strip it), `Remove Selected Step` has no arg form (h.form timed out), cursor expectations were relative to a stale k, step order (keys now run before the slow undo steps), Inspection wait raised to 150 s.
- Observation (possible product defect, TS): after clicking a tree row the focus stays on the row `button`; `controlOwnsKeyboardEvent` (`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts`, the `closest('button,...')` clause) makes the row own ordinary keys, so Delete/Backspace and `[`/`]` do nothing until focus moves to the viewport. Decision for the coordinator: intended widget ownership, or tree rows should not own Delete. Not changed.
- Observation: Undo of a step removal restores the steps but not the cursor (3/4 after undoing, was 4/4). The cursor is on the config lane, outside history.

## Undo latency (item 2)
Evidence: first Undo after Add Step 23.9-25.4 s in every run (light and default Firefox prefs, so not the `wasm_optimizingjit=false` pref); Redo 5-17 s; Add Step about 1 s. Durations of 24.5 s recur for Undo, for the second setStepEnabled toggle and in A15 (24,576 / 24,580 / 24,827 / 24,982 ms). Inside the window the main thread is idle: PerformanceObserver `longtask` entries = 0 and the 100 ms timer loop never slips over 114 ms (`w-diag-report.json`), and the live log has no console output during it. The shell warning is `command stalled: process undo has held process#1's lane for 5000 ms (stage: settling the acknowledged turns)`, raised from `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts:479`. Conclusion: the time is spent in the guest/worker turns (history reprojection through the brep kernel), not the TS shell; the lane is held until the guest settles. In one run (w-lat) a second Undo after Redo took 0.5 s, so a cold reprojection cache is a candidate. No TS fix possible; needs guest profiling (Rust).

## transfer (`gen-actions-transfer.py`, run x-transfer on 9542): exit 1, run.passed false, 22/23 steps pass
Pass: baseline; Export Model STEP (25686 B, `ISO-10303-21`), OBJ (4107 B, `v `/`f `), STL (3084 B = 84 + 50 n), GLB (3616 B, `glTF` v2, length matches); Export Document (9784 B `.semio-archive`); Import Document restores Timber Beam, 4 steps, 0.1740 m3, identical rows; Load Model with a Box STEP (9061 B) gives stock "Imported STEP" 1.0 m3; garbage file shows "The model file cannot be imported." with the document unchanged.
FAIL: Load Model with an oversized file (24,576 + 1,014 B): no notice. Root cause: `request_file_open` Err branch only logs `[TRACE] wgpu-shell file picker refused` and returns an empty list (treated as cancel), file `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/🦀️.rs` lines 250-256 (native variant about 207-244 likewise). The TS path in `⚡️host-effects/📥️document-load-effects/🟦️.ts:135-138` does notify `import-size-limit`. Needs a typed refusal plus notice, then a rebuild. Side note: the Demo document's STEP export (25,686 B) exceeds the 24,576 B Load Model limit, so an exported full document cannot be re-imported through Load Model.

## viewer (`gen-actions-viewer.py`, run x-viewer on 9544): exit 1, run.passed false, V0-V10 pass, V11-V14 fail
Pass: editor baseline, viewer role switch, canvas drawn, viewer Actions exactly Copy, Export Document, Import Document…, no editor actions, Delete does nothing, switch back keeps document (4/4, 0.174, same rows) when no viewer action ran.
FAIL: viewer Copy ("The input could not be delivered") and Export Document (no download; `shell.documentTransfer.export-failed`): `UnsupportedOwner: registered reserved viewer route lacks its original producer`, from the viewer trait default `build_reserved_tool_job` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/👁️artifact-viewer-trait/🦀️.rs:199-201`); the process viewer does not override it. Following a refused viewer turn, switching back to Editor fails with the same error and the app stays in the viewer (suspect held refusal, `🔨️modules/🎭️actor/🎟️retained-turn/🟦️.ts:81`, not confirmed). Rust fix plus rebuild.

## history and selection (`gen-actions-history.py`, run x-history on 9543): exit 1, run.passed false, 28/31 steps pass
Pass: Commit Checkpoint (Check In count resets, command row), Checkout Checkpoint (document returns to 5 steps, about 25 s), Create Alternative (ALTERNATIVES section with two rows), Switch Alternative… to main line (6 steps) and back (7 steps, about 24 s each), row selection and Clear Selection (aria-selected, Inspection), viewport pick selects the stock, Set Granularity geometry/face and geometry/object accepted, Set Selection Mode offers Single and Multiple and is accepted.
FAIL (features do nothing):
- B1 Select All: no selection. Domain `geometry` is declared `hierarchy: flat` (`🌎️hub/🧩️compositions/🏭️process/🧩️component/🔣️.json` about line 5800), so `resolve_domain_topology` is empty and SelectAll selects nothing (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs:112`, SelectAll arm about line 387). Rust fix.
- B2 Copy/Paste…, B3 Cut/Paste: no step added or removed. The process editor implements none of the clipboard hooks (`copy_fragment`, `paste_operations`, `cut_operations`, `clipboard_media_type`; default `None` at `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs:351`), so `EditorClipboardWork::emit` returns `Emit::default()`. Rust fix in the process editor.
Gaps (not proven): granularity/mode have no observable pick difference; invalid granularity shows no notice.
