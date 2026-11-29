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
