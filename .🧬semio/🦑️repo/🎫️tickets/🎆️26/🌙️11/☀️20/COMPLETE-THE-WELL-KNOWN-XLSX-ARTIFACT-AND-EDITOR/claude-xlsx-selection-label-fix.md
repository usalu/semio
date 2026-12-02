# Xlsx cell selection (aria-selected) and sheet tree label

## Bug 4: sheet tree label did not show
Root cause: the label was projected correctly ("Sheets"/"Tabellenblätter" reached the section header), but the renderer's `Tree` root (`role="tree"`) had no accessible name at all; the header was visible text only. Not stale wasm, not an override.
Fix: `TreeRootProps.label` -> `aria-label` on the tree root (`🌳️Tree/🧩️props`, `🌳️Tree/🟦️.tsx`); the interpreter names a tree after its section headers (`treeAccessibleName` in `🗣️Interpreter/🧱️node-tree/🟦️.tsx`), for detached sections too.
Test: renderer test "names the sheet tree after its section header" in `🗣️Interpreter/🧪️tests/📊️table-picks/🟦️.tsx` (Testing Library `getByRole("tree", {name})`), vitest 12 passed.
Served build: `a11y:sheet-tree-label` pass, `aria-label="Sheets"`.

## Bug 3: cells never aria-selected
Three independent breaks, traced intent -> selection state -> presence -> renderer:
1. Presence projection: `OriginalRenderInteractionStamp::stamp_and_cache_interaction_ui` (`🧵️instance/👷️jobs/📥️staging/🧵️instance-root/🦀️.rs`) derived presence only for nodes of a `Component::Tree` with a domain, keyed by node key. A `Table` with `interaction_domain` produced no presence, so `overlay.byKey.get(cellId)` was always empty. Now a table's domain covers its rows and presence is derived per `TableRow.cell_ids` entry (`derive_key_presence`), retired like tree rows.
2. Selection mode: the `cells` domain declared `[Single, Multiple]`; the default mode is the first declared, and `next_selection` in Single mode keeps only the last target, so shift+click/drag/shift+arrows collapsed to one cell. Now `[Multiple, Single]`.
3. Hierarchy: `cells` declared `Topology` but the xlsx editor publishes no topology; every document change would then prune the selection as "ids no longer exist". Now `Flat` (no structure, no pruning).
Files: `📕️xlsx/.../🧱️base/✏️editor/📋️clipboard/🦀️.rs` (domain declaration).
Test: native `a_table_cell_pick_publishes_presence_keyed_by_the_cell_id` in `🔬️plugin-runtime-plugin-builder-contract-part-3/↪️reserved-undo-ui-stamping-and-selection/🦀️.rs` (written, not run: the test crate gate was not run here).

## Results (served S build, rebuilt wasm 14:32)
- Before the fixes: 21/30 (en), no cell ever aria-selected, tree label missing.
- After the three selection fixes and the label fix, three runs per locale: `e2e-clipboard.ts en|de` exit 1 each time, 27/30 to 28/30. Passing now: a11y:sheet-tree-label, a11y:grid-multiselectable, click, shift+click, copy, paste with shifted formulas, saved-file oracle, cut, undo/redo, sheet move.
- Still failing, alternating between runs: `picks:drag-extends-rectangle` (selection one row off: A3:B4 or A2:B4 instead of A2:B3) and `picks:shift-arrows-extend-rectangle` (stays A1). In an isolated probe (`claude-arrows-probe.ts`, six repetitions) shift+arrows gave A1:B3 every time, so the failure only occurs after the preceding shift-click/drag steps. Suspected cause, not proven: a late host re-render after earlier pick intents shifts the layout or drops focus. Test hardening (settle waits) did not remove it.
- `tsv:*` fail as described below (feature gap).
- `e2e-history.ts en`: exit 1, 68/69; `a11y:sheet-tree-label` PASS (aria-label "Sheets"); the one failure is not from this work.

## Remaining gap (not a selection bug): outside TSV paste
`tsv:plain-text-pastes-verbatim` / `tsv:saved-file-oracle` fail: the shell only ever pastes its retained in-app copy fragment (`pasteActionWithRetainedFragment`, `clipboardFragmentRef`); nothing reads `navigator.clipboard` on paste and copy never writes the system clipboard. So text from outside the app cannot reach the guest `decode`. Fix needs a shell-side read of the system clipboard on paste (prefer it when it differs from the retained fragment's text) building a `text/tab-separated-values` fragment; not done here.
