# 🧊️ Generation3d browser journeys, 2026-12-22

Nothing here ran in a browser. No journey is known to pass.

Folder: `✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/`.

## Journeys added (each in English and German)

| Id | Covers | Steps × ms |
|---|---|---|
| `build` | "No example", add Box and Fillet from the catalogue, connect them; the document holds exactly those two and shows the solid | 11 × 5454 |
| `build-value` | saved Box Fillet graph: Size 2 to 2.1 in the inspector, require the solid | 9 × 6666 |
| `generate` | add a generation, Size 2 to 2.1, require the previewed solid, back to Edit | 10 × 6000 |
| `transform-move`, `-rotate`, `-scale` | one gumball drag each, geometry must change | 8 × 7500 |
| `delete-undo-redo` | Delete, Ctrl/Cmd+Z, Ctrl/Cmd+Shift+Z by keyboard | 11 × 5454 |
| `import` | Ctrl/Cmd+O, deliver a 3×2×1 OBJ box, require the evaluated solid | 8 × 7500 |
| `export-obj` | OBJ export, parsed and checked like the STL export | 8 × 7500 |
| `all-examples-1` to `-5` | two examples each (one in part 5): exact widget set, every widget `ok`, geometry of a previewed node | 2 × 30000, 1 × 60000 |

`export` (STL) changed: its Execute button is located `within` the "Export Artifact" section header.

No step uses `fill`: the suite law refuses spelled `text` objects in the matrix.

There are **9 bundled examples, not 11**. The 11 in the coverage note matches the 11 sub-folders of `📚️examples`, two of which (`📚️catalogue`, `📦️packages`) are not examples.

## Step time against measured evaluation

Notes in `☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END/`:

| Measured | Source | Applied to |
|---|---|---|
| 5.013 s, Box Fillet, five nodes | `📓️procedural-end-to-end-1215.md` line 114 | every step of `build`, `build-value`, `generate`, `transform-*`, `delete-undo-redo`, `import`, `export`, `export-obj` |
| about 25.3 s, Mesh Workbench, seven nodes (older extensions, loaded host) | `📓️3d-performance-current-source-1215.md` line 3 | every step of `all-examples-*` |

Every row satisfies `budgetMs × steps ≤ 60000`; the limit is unchanged. A test in `🎬️workflows` pins both floors.

Caveats: older records are far slower (up to 195 s, `📓️hop-latency.md`, on defective builds) and cannot fit the cap. `📓️status-and-speed-1215.md` reports 5 to 8 s per node in one staged state, which these rows would also miss. Box Fillet has no measurement for a first export download or an OBJ import. The older rows `evaluate-mesh-workbench`, `edit` and `undo-redo` wait for Mesh Workbench with less than 25.3 s per step; I did not change them.

## Step kinds the matrix does not have

No schema was extended. Selecting in a native `<select>`, dragging on the 3D canvas, choosing a file and reading evaluation status are `verify` steps implemented in `🧪️tests/🎬️workflows/🟦️.ts`, with expectations in `🔣️.json` and their schema in `🧬️schema/🔣️.json`.

Limits of that choice, all inside `page.probe`:

- the connection selects are set by value plus a `change` event, found by their `data-testid`;
- the gumball is driven by synthetic `PointerEvent`s, using the host's `data-gumball-hits` and `data-gumball-handle-hit`;
- the file picker is intercepted by replacing `HTMLInputElement.prototype.click` until the file is delivered;
- status is read from the node graph host's `data-status-json`.

So these four are weaker than real user input. A runner change would remove the first three: `select`, `drag` and `file` step kinds in `🧪️testing/🧮️matrix` (schema, `MatrixPageV1` using `selectOption`, `page.mouse`, `filechooser`).

## Framework fixture

`🧪️testing/🧭️journeys/🧪️tests/🧫️fixtures/🔣️.json` is updated: `all` and every case's `selected` list the new ids in suite order, computed with the logic of the law's Python oracle. `generation2d.json` was not touched. **The law run is pending.**

## Static verification

**No test has run, and no journey has run.** Earlier attempts ended with exit 75 (`promotion-in-flight`, runs `20261222T140732011Z-22716-8tr6zw` and `20261222T150238591Z-47614-vb70ar`). The last one (`20261222T161957523Z-89389-5dix1m`) was cancelled, exit 130, while `repo` waited for files that had not replicated.

Pending: `🎬️workflows/🟦️.test.ts`, `📤️export/📐️obj.test.ts`, `📤️export/📐️stl.test.ts`, `🔬️box-fillet-scene/🟦️.test.ts` and the framework law.

A script of my own, which is not a test run, found: every journey file exists, journeys and matrix rows correspond one to one, every row has at most 32 steps and fits 60000 ms.

Ids, labels and roles were read from source, not from a rendered page.

## Unverified until a browser runs

- Catalogue: the group rows `Brep / Primitives 3D` and `Brep / Features`, ArrowRight opening them, the windowed rows materialising, and the operator summary being part of the row's accessible name.
- Generated widget ids `brep_prim3d_box_2` and `brep_solid_fillet_2`; node names "Box", "Fillet" and "Size".
- The sliders accepting ArrowRight.
- Utility buttons carrying the ids `move`, `rotate`, `scale` and being visible.
- The gumball appearing from a row selection, its handles being hit by synthetic events, and pointer capture accepting them.
- The export form section header having role `button` and containing Execute.
- OBJ import yielding `imported-geometry` and three evaluated widgets; OBJ export keeping units and axes.
- Delete, undo and redo reaching the editor while the 3D canvas has focus.
- `generation3d` product code is being changed by another agent; labels read today may move.

## Export rows, second pass

`export` and `export-obj` were too tight: an earlier staged run reached 4 of 5 evaluated nodes at a 5400 ms step deadline. Both rows now have 8 steps at 7500 ms (60000 ms, limit unchanged). Removed: the three "status not visible" expects (implied by 5 nodes being `ok`) and the Execute count expect (the download target already fails on two matches). Not run in a browser; 7500 ms for a cold evaluation or first download is unproven.
