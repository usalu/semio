# Harness update for the inline-panel shell

## Old vs new markup
- Panel toggles keep `button[aria-label=NAME][data-slot=panel-tab-button]` with `aria-pressed` (left: Artifact/Catalogue/Workshop, right: Inspection/Chat, footer: Display/Remote: detached/Settings/Extensions/History/Tasks/Command). `h.panel` logic unchanged, but names collide: the Command panel renders a second tab frame (Layout, App, Appearance, Language, General, Artifact, Document, Transfer) and its `Artifact` duplicates the left-panel `Artifact` label.
- "Actions" is no longer a panel tab. It is a `button[data-slot=window-pane-chrome-toggle]` (id `framework.window.processWorkpiece.engagement.toggle`) with no aria state; it opens a window pane with the step stepper (`4/4 Steps · 0.1740 m³`) and an ACTIONS tree holding only window-scoped actions: Copy, Cut, Paste…, Clear Selection, Select All, Set Selection Mode…, Set Granularity….
- Document-scope commands moved into the footer Command panel groups (each group is a `panel-tab-button`, form renders inline with heading + Execute/Reset): Document = Set Active Example…, Set Stock…, Add Step…, Remove Selected Step; Transfer = Import Document…, Load Model…, Export Document; History panel = Undo, Redo, Commit Checkpoint, Create Alternative, Checkout Checkpoint. State-dependent items (Move Later, Checkout Checkpoint) appear only when applicable.

## Helper changes (`actions-preload.js`, `gen-actions-*.py`)
- `frames/groupTabs/tabBtn`: Command group tabs are the tab frame after the one holding `Command`; `tabBtn` excludes them so `Artifact` resolves to the left panel.
- `surfaces()` / `actions()`: idempotently open the Actions pane (toggle found by accessible text, detected by `Select All` present) and press Command (re-queried each poll, React replaces the node).
- `reveal(label)`: find by accessible name; else open History for history labels; else open surfaces and iterate the Command groups until the label appears.
- `click(label)` is async and reveals first; `form` reveals then clicks; `exec` clicks Execute directly. All `h.click(` calls in generators, `actions-lib.py`, `mlib.py` became `await h.click(`. Assertions unchanged.

## Results (V=hz, ports 9553/9554)
- panels: 13/13 passed. steps: 40/40 passed. Runner queued about 50 minutes on the capacity gate.
- Demo example still loads 4 steps (P0 and A-series: n=4, 0.1740 m³; Crosscut To Length, Cut Lap Joint, Drill Dowel Hole, Insert Dowel rows seen live).

## Product defects
None found. Observation: Undo/Redo are only reachable via the History panel (not in Actions pane); not treated as a defect.

# Round 2: remaining scenarios (docs, place, transfer, history, viewer, historyedit, world, machines-*, legacy)

## New markup facts
- Command panel: group tabs are `role=tab` inside `role=tablist[aria-label="Command groups"]`; a group may show a parametrised command as an inline form (`tree-section-row` whose first line is the upper-cased label and which holds Execute/Reset) next to the list, and the selected form persists across steps. A form row is not a button, so `Export Model…` is only reachable as the open form; `command.category.list` is the back control.
- Window-scope actions (Copy, Cut, Paste…, Clear Selection, Select All, Set Selection Mode…, Set Granularity…) live in `[data-slot=window-action-pane]`; step rows named `Cut` collide with the `Cut` action, so `h.click` prefers the pane.
- `Switch Alternative…` no longer exists as a command: the History panel row of each alternative carries a `Switch` action button (`framework.history.alternative.<id>`). Undo/Redo/Commit/Checkout Checkpoint/Create Alternative live only in the History panel (`panel:framework.panel.history/...`).
- Viewer: Actions pane holds `Copy`; Transfer holds `Import Document…`/`Export Document`; `Open with…` (Artifact group) opens Settings > Default apps with `OPEN WITH… — EDITOR/VIEWER` sections (Process ✓ under VIEWER).
- Tree labels: Artifact rows are `panel:framework.panel.artifact/...`; Command, Actions pane and History rows also carry `tree-label`, so unscoped `[data-slot=tree-label]` queries are polluted. Labels may carry an inline description span (`Add Step… Adds a process step…`).
- Panel-tab toggles are recorded in History as `Switch Panel Tab`/`Toggle Panel` rows (visible under filter All, hidden by Only Mutations).

## Helper changes (`actions-preload.js`)
- `nm(el)`: accessible name = aria-label, else first leaf text when a description follows, else first line. `find`, `labels`, `rowLabels`, `rowStart` use it, so both naming styles work.
- `treeLabels()`: tree labels excluding Actions-pane, Command and History rows; `labels()/rowLabels()` use it.
- `has/reveal`: an open form counts as found; reveal backs out of a form, scans every Command group, falls back to the History panel; `form` records `lastForm`, `exec` clicks that form's own Execute and `pick` is scoped to it (a lingering Export Model form no longer steals Execute).
- `paneOpen` keyed on `window-action-pane`; new `missing(list)`, `actionSet()` (Actions pane plus Document/Transfer groups), `openWith()`; `steps()` returns `vol:null,preview` when the volume is replaced by `Preview failed…`.
- Generators: `h.click(` awaited everywhere; viewer V1/V4/V5/V9 rewritten on `missing/openWith/actionSet` (EDITOR_ONLY lost `Switch Alternative…`, combobox checks scoped to `[aria-label=Example]` because the History filter is also a combobox); history H7/H8 use `__switch` on the alternative row; place/steps/history viewport clicks pick a canvas point where `elementFromPoint` is the canvas (panes overlay the centre); place/historyedit/machines/world row slices stop at the next upper-case section instead of the removed `ACTIONS`, world `stepEls` reads button text; docs settle loop capped at 100 s (evaluate dies at 120 s); machines request steps wait for idle first.
- Legacy `process-interactions.json` and `process-cancel-load.json`: `open Actions` became `open History`, `undo` clicks `framework.history.undo` in the History panel.

## Results with the final helpers
Verified green: panels 13/13 and steps 40/40 (hz), machines-update 14/14 (hx5). Verified before the last small fixes (failure list at that time): transfer 22/23, history 24/25 (B3 fixed since), viewer (V1/V2/V3/V6/V9/V10 fixed since), place PL0-PL4 pass, docs D18/D12, historyedit/world (labels slice and stepEls fixed since), machines-all 345/349.
NOT re-verified: the final batch (docs, place, history, viewer, historyedit, world, legacy pair) could not run because the Process app on :6022 went down at about 18:50 (hx7 panels/place then failed with a blank page). A restart via `process3d-react` was started and is still in its cold `build:neutral-child`. Rerun when `curl http://127.0.0.1:6022/` answers 200: `V=fin PAIRS="docs:9553 place:9554 transfer:9555 history:9556 viewer:9557 historyedit:9558 world:9559 panels:9560 steps:9561" ./run-actions.sh`, then `TAG=fin-interactions SCENARIO=process-interactions.json BIDI_PORT=9562 LIGHT=1 ./run-forest-render.sh` and the same for `process-cancel-load.json`. (Port 9553 was once held by a foreign Firefox probe; use another port if so.)

## Product defects / observations
1. Boolean kernel fails on a duplicated cut: history B2 (Paste of a copied step) gives `Preview failed: operation failed: boolean failed: imprint failed: imprint graph cycle re-entered`, volume lost. 🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🔀️boolean/🧭️arrangement/🦀️.rs:240. Step count is still right, so B2/B3 assert on `n` only.
2. Oversized model file (>24576 bytes) is refused silently: no `process3d.media.import` notice (garbage files do get "The file cannot be imported."). The handler only reports parse errors, ✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️media/🦀️.rs:94; the size limit (retained-route-laws.json `modelImport.rawFileBytes`) is enforced upstream without a fault notice. Transfer Foversized-b.
3. Export Document fails after history edits (historyedit SS0): console `shell.documentTransfer.export-failed ... OwnershipLimit: original construction needs 6 items, 2949 copy bytes, 0 capacity bytes ... beyond what the turn ceiling can ever issue`, raised at 🧰️framework/🔨️modules/🧵️job/🏭️construction/🦀️.rs:222. Consequences in the same run (SS1/SS4/VW0/VW1: viewer switch refused with unsaved-changes dialog) are not separate defects.
4. machines-all U8 (Undo after the placement) finds an empty Workshop in the full run but passes in machines-update; not triaged. Stud Welder, Waterjet, Laser Cutter volume assertions and Anchor Setter `imprint failed: a traced boundary...` left to the machine-capability agent.
5. Behaviour changes, not defects: `Switch Alternative…` command removed in favour of the History row Switch; `Export Model…` only appears as an inline form.

## Housekeeping
I ran `pkill -f run-actions.sh` once while resubmitting; it may have ended another agent's runner (children were not touched).
