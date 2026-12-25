# 🖋️ Item 28 (export half): DXF export of sheets

Status: written, **uncompiled**, Rust tests not run. Not wired (rows in `registry-rows-1223.md`, item 28).

## Where (`A/🚪️io/📤️export/📄️sheets/🖋️dxf/`)

- `🦀️.rs`: `sheet_dxf_snapshot`, `sheet_dxf`, `sheets_dxf`; `✂️clip/🦀️.rs`; `🧪️tests/🔬️unit/🦀️.rs`; `📦️packages/🦀️rust` = new crate `semio-s-artifact-bim-model-sheets-dxf`.
- Fixture and oracle: `A/🧪️tests/🧫️fixtures/🚪️sheets/✂️dxf-viewport/{🔣️.json,🐍️.py}`.

## What it writes

- R12 (`AC1009`) through the stdio DXF codec, one file per sheet, paper millimetres (`$INSUNITS` 4), origin at the bottom left of the paper.
- Reuses `sheet-layout`, `view-linework`, `ViewMap::point` and `sheet_marks` (frame, title block, revisions, captions, schedules), so no sheet geometry is duplicated.
- Viewport linework is scaled and cut to its window; arcs stay arcs (bulge).
- One layer per depicted kind (`wall-cut`, `dimension-line`, …) plus `sheet-frame`, `sheet-title-block`, `sheet-revisions`, `sheet-captions`, `sheet-schedules`. Hidden lines use a `DASHED` line type.

## Lossy

- Fills and hatches become outlines; service colours of MEP are not written; all layers are colour 7.
- Dimensions are exploded into lines and texts, not `DIMENSION` entities.
- A view text is kept only if its anchor is inside the window (no glyph clipping). No bold face.
- No `IoMechanism` serializer: `ModelSnapshot → dxf r12` is already the plan export, and a sheet set is several files.

## Checked

- ezdxf is not installed. The oracle is standard-library Python: it clips the 7 fixture paths by dense sampling, checks the paper placement, and audits DXF files by group codes (and with ezdxf when present).
- Ran `python3 -I 🐍️.py`: 7 cases agree; the audit passed a small hand-written DXF. It has not seen a file written by the Rust code.

## Open

- Apply the registry rows (export-sheets format `dxf`, labels, chrome, manifest, workspace, dependency).
- Compile and test. `the_committed_room_sheets_are_reproduced` fails until the room files are blessed once with `BIM_BLESS=1`; then run the oracle, which audits `🚪️sheets/🏠️room/*.dxf`.
