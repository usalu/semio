# 🧭️ 19: 2D operator, export, import, gesture and large-document journeys (patch only)

Patch: `19-journeys-operators.patch` (`patch -p1 -F0`), after the whole `generation3d-next/apply-all.sh` list (stack A). It applies without reject to a scratch copy of stack A. `apply-all.sh` not edited: append `2d:19-journeys-operators` after `2d:a1-test-repairs`.

## Run

Apply stack A and this patch, build and serve the `generation2d` variant on 6021, then from the repo root (one file at a time, so only one browser pair runs):

```sh
export SEMIO_TEST_SERVICE_ORIGIN=http://127.0.0.1:6021 SEMIO_TEST_FILE_OFFLOAD=never SEMIO_LANGUAGE=en
J='✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🧪️tests'
repo test-file -- "$J/🧮️operators/🟦️.test.ts"
for f in "$J"/{👁️preview-*,👯️duplicate,📦️group,🔀️reconnect,📋️copy-paste,🗻️large-document,🗂️export-formats,📥️import-svg,📥️import-dxf}/🟦️.ts; do repo test-file -- "$f"; done
```

Each journey file runs English and German. `SEMIO_LANGUAGE` only sets the language of the command's own lines.

Alternative on an own instance (rebuilds; not the 6021 server): `repo journeys '✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json' --all`.

Also changed code to test: `repo test-file -- '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🧪️tests/🟦️.ts' '🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🧪️tests/🟦️.ts'`.

## Rows (34 new, 47 journeys)

| Rows | What they check |
| --- | --- |
| `preview-*` (26) | all 71 draw operators, by row key: the node's result type or value in the outline, no listed problem, preview ink inside and reaching the table's envelope |
| `duplicate`, `group`, `reconnect`, `copy-paste` | outline buttons and chords; widgets and wires read from the flow window; undo |
| `large-document` | Demo doubled three times to 32 widgets (select all, duplicate), then a generation, a width edit and its preview |
| `export-formats` | SVG (saxes), PDF (pdf.js), PNG (pngjs), DXF (group codes) of the Demo |
| `import-svg`, `import-dxf` | the command's file chooser, the new note and `draw.io.scene` node, preview, undo |

Table: `🧪️tests/🧮️operators/🧫️fixtures/🔣️.json`. Law: `🧮️operators/🟦️.test.ts` (table equals the draw catalogue; every operator is added and verified).

## Shared files changed (outside the generation2d journey folder)

All under `🧰️framework`:

- `🦑️repo/…/🧪️testing/🧮️matrix/🟦️.ts`: step `{"do":"upload","target","key","filename","content"}`, `MatrixPageV1.upload` (Playwright file chooser).
- `…/🧮️matrix/🧬️schema/🔣️.json`, `📖️texts/🔣️.json` (`step.upload`, en+de), `🧪️tests/🟦️.ts` (two cases, fake page).
- `💻️os/…/🧪️testing/🧭️journeys/🧪️tests/🧫️fixtures/generation2d.json`: selection vectors.

No `a9` patch existed when this was written, so no 3D helper is reused. 3D can reuse the `upload` step; no generation3d file is touched.

## Checked (scratch only)

Ajv admits matrix and suite; 32 steps and 60000 ms per row hold; one journey per row; no spelled label; imports resolve; esbuild parses the TypeScript; the Python selection oracle reports no failure. **Not run:** suite law, matrix tests, typecheck, any browser.

## Assumptions the first browser run has to confirm

- Those of `06-notes.md` (arrows and `End` on a closed `select`, catalogue rows within the rendered window, new nodes in creation order).
- Preview draws every node's drawing; unstyled outlines are darker than 160; 1 unit is 1 CSS px at the canvas centre. The envelopes in the table come from operator defaults read in source; `y` orientation of arcs and sectors and the text box are loose guesses.
- Evaluation and scene paging finish within 1.9–2 s per verify step (the row limit leaves no more for 30-step rows).
- `list.pack` accepts a drawing by keyboard and its list wires into `drawings` inputs.
- Chords pressed on an outline node button reach the graph's key handler; `mod+c` / `mod+v` work in headless Chromium.
- The "Import Drawing…" tree item is present after `mod+shift+e`, and the picker opens within the user activation.
- The DXF importer accepts an `ENTITIES`-only file.
- Duplicate copies the wires among the selected nodes only.

## Not covered, and why

- **Preview of one operator alone** for wired operators: the 2D editor has no per-node preview switch, so the source stays in the picture. Operators that are invisible or identity with defaults (fill, opacity, fill rule, translate, rotate, scale, matrix, skew, fit, align, distribute, groups, reverse, simplify, close) are therefore told apart by their node result only, not by pixels. Non-default parameters need 4–8 more steps each.
- **Colours and exact geometry** in the preview: only the ink box is read.
- **A drawing wired straight into a list input** (align, distribute, layers, named group, the three "all" booleans): the port type rule refuses `draw.drawing` → `list`, so the journeys go through `list.pack`. Whether it should be refused is a product question.
- **Drag gestures** (reconnect by dragging a wire end, group by marquee, canvas duplicate drag): the matrix has no pointer steps and nodes are canvas pixels. Reconnect is disconnect plus connect in the keyboard form; the graph's `reconnect` row is therefore not exercised.
- **DWG and PDF import**: binary files; the upload step carries UTF-8 text.
- **Import notices and refusals**, **paste between documents**, **cut**, **paste of more than 64 nodes**: not journeyed.
- **Documents over 30 widgets from a file**: no example of that size exists; the journey builds one.

## Review by a second reader (careful reading, nothing built or run in a browser)

Fixed in the patch:
- `import-dxf` would fail while correct: a CAD line's width is canvas extent / 500, so the 18-unit fixture painted a 0.036 px line. The fixture now states `$EXTMAX 1000 14` (2 unit lines) and the import ink box allows 2 units of stroke around 0..20.
- `large-document` would pass with a stale preview: one `ArrowRight` (31) lies within the edge-sampling window of the untouched 30-wide copies. The slider now moves five steps (35) and `generated-preview` requires the right edge of the ink at 35.

Read and left as is:
- The framework has no skip or disabled switch: matrix rows and suite journeys are closed schemas, and the suite law fixes the `test` call form.
- Command and format labels are still `pattern`s over product text (as in the existing export rows), against the matrix's own rule.
- Invisible-by-default operators are told apart by node result only.

## `b2-direct-wire-journey.patch` (off until stack B)

One row `preview-direct-wire` (en, de): Rect wired straight into the `drawings` list input of Align, with its journey file, suite entry and selection vectors. It is in no apply list, which is what keeps it off. Apply after 19 (`patch -p1 -F0`) only together with the list-input rule of `../flow-extensions-next/03-list-input-rule.md`, which has no patch yet.

Checked on a scratch copy: both patches apply with `-F0`, the Python selection oracle reports no failure without and with `b2`.
