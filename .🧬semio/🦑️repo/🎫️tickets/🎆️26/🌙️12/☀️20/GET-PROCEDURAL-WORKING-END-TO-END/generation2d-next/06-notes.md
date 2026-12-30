# 🧭️ 06: 2D journeys for gradient export, new operators, keyboard wiring and localized names (patch only)

Patch: `06-journeys.patch` (`patch -p1` from the repo root). It now **requires** `generation3d-next/98-row-key` (row keys), `07-keyboard-connect` and `08-localized-names`.

## Apply order that was verified

`generation3d-next/00`, `98` → 2D `01`, `02`, `03`, `07`, `08`, `06` → `generation3d-next/99-journeys`: all apply on copies of the live files without fuzz, offset or reject.

`generation3d-next/99b-sweep-journey` then **fails 2 hunks** (`🎬️workflows/🔣️.json` and its schema). No 2D patch touches those files; the rest of the 3D batch was not applied, so it may be what 99b expects.

Also checked: Ajv admits the matrix with the patched schema, label references resolve in en and de, every row is within 32 steps and 60000 ms, TypeScript parses. **Not run**: suite law, typecheck, cargo, vitest, browser.

## Journeys

| Id | Steps × budget | What it does |
| --- | --- | --- |
| `gradient-page` | 30 × 2000 ms | Demo + linear gradient; SVG gradient and PDF shading |
| `gradient-cad` | 31 × 1900 ms | same; PNG colours, DXF entities, loss notice in en and de |
| `empty-export` | 29 × 2000 ms | empty document; Rect into Preview and Export SVG by keyboard; export; disconnect one wire |
| `operators-path` | 30 × 2000 ms | Start Path → Line To → Offset Path → Mirror |
| `operators-star` | 16 × 3700 ms | Star → Offset Path |
| `operators-pivot` | 27 × 2200 ms | Rect → Rotate, typed angle 180 and pivot X 20 |
| `build` (changed) | unchanged | catalogue rows by key: the patterns `Rect`, `Slider`, `Inputs` would fail in German after 08 |

Catalogue rows are found by `rowKey` and their label button is matched against `flow-words` / `draw-words` (new catalogue sources), so the visible row name is checked in each language. Node names are checked on the accessible outline's node buttons. Keyboard connections choose options by position (`ArrowRight`, `End`), not by type-ahead, because names are localized. Numbers are typed with digit key presses: the suite law forbids `fill` (its regex rejects `"text":{`).

## Assumptions a first browser run has to confirm

- `ArrowRight` and `End` change a closed native `select` without opening it, on macOS too.
- Option order: nodes in creation order; the Demo is slider, rect, outline, preview.
- Catalogue group rows answer `ArrowRight` by opening and carry `data-ui-node-key` `procedural2d-play-catalogue.<section id>` (`draw/Shapes`, `outputs`).
- New rectangles get ids `draw_shape_rect_<n>`.
- The number buttons of a node are drawn at the default zoom (port rows are level-of-detail dependent) and can be pressed where new nodes land.
- `draw.style.stroke` keeps the gradient fill; `mod+shift+e` reopens the export form; downloads fit 1900 ms (PNG and PDF are the risk); the DXF notice is still up when polled.
- Preview: unstyled paths are darker than 160, 1 unit is 1 CSS px at the canvas centre, no grid or gizmo is that dark.

## Still not covered

- Visible node names **on the canvas** and catalogue group titles: the canvas is pixels, and a group row has no label button. Node names are checked in the screen-reader outline only.
- Port names in the keyboard form stay channel codes (08), so no per-language check there; German port names are checked only on the rotate number controls.
- `Disconnect …` buttons have no stable id and their name is a template, so the wire is picked by position.
- Reset of a typed number: both editors refuse `null` (07).
- Import of a file: the journey framework has no upload step.
- One graph with all new operators: 32 steps per row and 6 per connection.
- Gradient colours cannot be typed (only numbers are editable); the defaults are used.
