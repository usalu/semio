# ◻️ puzzle 2d: import/export cells

State on 2026-12-23: **written, not compiled, not tested**. `mesh-matrix.py` reports `◻️2d: complete` (declared and mounted only). The `Cargo.lock` of `◻️2d` must be refreshed first ("manifests ready" sent to the coordinator).

A = `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any`. Proving tests: `T` = `A/🚪️io/🧪️tests/🔁️board-round-trip/🦀️.rs` (fixture `A/🚪️io/🧪️tests/🧫️fixtures/🔁️board-round-trip/🔣️.json`), `E` = `snapshot_picture_export_and_import_round_trip_through_the_editor` in `A/✏️editor/🧪️tests/🔬️unit/🕹️gumball-region-set-verb-and-snapshot-laws/🦀️.rs`.

| cell | state | proving test (oracle) | result |
|---|---|---|---|
| import json | written | T `json_and_txt_keep_the_whole_board` | not run |
| export json | written | same | not run |
| import txt | written | same | not run |
| export txt | written | same | not run |
| import svg | written | T `svg_round_trips_…`, `a_foreign_svg_maps_shapes_…`; E | not run |
| export svg | written | T `svg_round_trips_…` (roxmltree); E | not run |
| import dxf | written | T `dxf_round_trips_…` | not run |
| export dxf | written | same (acadrust) | not run |
| import dwg | written | T `dwg_round_trips_…` | not run |
| export dwg | written | same (acadrust) | not run |
| import pdf | written | T `pdf_round_trips_…` | not run |
| export pdf | written | same (lopdf) | not run |
| export png | written | T `png_is_read_by_an_independent_decoder` (png) | not run |
| import png | n/a | not a target (not in the matrix row) | |

## Editor
- `exportSnapshot` has a `format` choice (json, txt, svg, pdf, dxf, dwg, png) with en/de labels that state the losses; notices are shown as a shell notification.
- `importSnapshot` takes dropped files, `openImportSnapshot` opens `.json .svg .dxf .dwg .pdf .txt` (read as data URL); import notices are shown as a notification.

## Gaps and limits (known from the code)
- A segmented (large) export cannot attach the loss notification; only the format label states the losses.
- Export and import are capped at 256 KiB.
- PDF import reads page 1 only and no texts of rotated pages; PDF labels outside Latin-1 become outlines and may not read back.
- An empty, unlabelled target region reads back as a node (export says so).
- Pictures do not keep handle ids, kinds, locks or hidden entries (export names them).
- The shared stdio `decode_drawing` has no PDF, so the board reader uses stdio pdf `decode_pdf`/`pdf_drawing`.

## Changes outside the leaves
- Removed the unmounted crate `semio-s-artifact-puzzle-2d-pdf-export` (and its two tests); the pdf leaf is now compiled in `text-inverse`.
- New dependencies: `text-inverse` (drawing-import, drawing-pdf-export; dev lopdf, roxmltree, png), `retained` (base64).
- Fixed: edges that sit on handle ids were not drawn.

## Next steps
1. After the lock refresh, check the workspace, then run `-p semio-s-artifact-puzzle-2d-text-inverse --lib -- board_round_trip io::tests` (T and the older io tests).
2. Run E and the editor unit crate (manifest laws, `invalid_snapshot_import_keeps_the_live_board_and_its_history`).
3. Unverified: the acadrust reader calls in T.

## Not run
Everything. One local build was queued and stopped before it compiled (new machine rule on lock files). The mesh check `🔀️io-mesh/🟦️.ts` is the coordinator's.
