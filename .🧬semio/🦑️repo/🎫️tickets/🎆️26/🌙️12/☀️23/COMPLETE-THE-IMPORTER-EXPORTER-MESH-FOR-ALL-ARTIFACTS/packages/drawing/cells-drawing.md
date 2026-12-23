# 🖍️ Drawing cells

Status values: done (passing test run by this agent), written (code in place, not yet proven), gap, n/a.

| cell | state | evidence |
| --- | --- | --- |
| import svg | written | existing leaf; editor command is now `importDocument` |
| import dxf | written | `📥️import/🧩️deserializers/🗿️artifacts/📐️dxf`, tests `dxf_keeps_layers_colours_widths_and_text`, `an_exported_dxf_reads_back_its_layers_colour_and_width` |
| import dwg | written | leaf `🖊️dwg`, test `an_exported_dwg_reads_back_its_layers_colour_and_width` |
| import pdf | written | leaf `📖️pdf`, test `pdf_keeps_paint_curves_and_text`, oracle `🔮️oracle/🟦️.ts` (pdf.js) |
| import json | written | leaf existed; now reachable by file open and drop, test `a_drawing_json_round_trips` |
| import txt | written | leaf `🔤️txt`, test `text_lines_become_text_layers` |
| export svg, pdf, png, json, txt | unchanged | existing owned serializers |
| export dxf, dwg | written | layers now keep the top-level layer names (was one `root` layer) |

## Resume here

State: all code written, nothing compiled or tested yet. `mesh-matrix.py` reports drawing complete (declared and mounted). Manifests are complete; waiting for the coordinator to refresh the locks of `.`, `✏️s` and `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing`.

After the lock refresh, in one batch (background):

1. `repo cargo --store=shared --configuration=prototype -- test -p <crate> --lib` (or one fleet `cargo check` of the drawing workspace first) for `semio-s-artifact-draw-drawing-read`, `-write`, `-model`, `-editor`, `-editor-commands`, `-editor-io-commands` and the artifact crate `semio-s-artifact-draw-drawing` (test `io_descriptors_match_neutral_fixture`).
2. `repo test-file -- <A>/🚪️io/📥️import/🧪️tests/🔮️oracle/🟦️.ts` and `<A>/🚪️io/🧪️tests/🔬️descriptor-parity/🟦️.ts`.

`<A>` is `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`. Likely first failures are type errors in the new leaves and editor files.

Changed: `<A>/🚪️io/{🦀️.rs,🟦️.ts}`, `📥️import/{🦀️.rs,🧱️lift,🧩️deserializers/{dxf,dwg,pdf,txt new,svg},🧪️tests,🧫️fixtures,📦️packages}`, `📤️export/{🦀️.rs,📦️owned}`, `🧬️schema/{🦀️.rs,📢️fault-notices}`, artifact `🦀️.rs` and `Cargo.toml`, `<A>/🚪️io/🧪️tests/🧫️fixtures/📇️descriptor-parity.json`, editor `🎮️commands/📥️import-document` (replaces `📥️import-svg`) and its wiring (editor, io-commands, play-app, manifest, proof-catalogs, bounded-commands, commands manifest, unit tests), browser tests and `🧪️publication-authority` fixture under `✏️s/🔌️plugins/🖍️draw/🧪️tests`.

## Decisions

- One editor command `importDocument` (picker and drop) replaces `importSvg`; labels in English and German.
- All imports except SVG go through the semio drawing hub and one lift (`📥️import/🧱️lift`).
- Kinds constants live in the model crate (`DRAWING_IMPORT_STDIO_KINDS`, `DRAWING_EXPORT_STDIO_KINDS`).

## Known gaps

- Export drop notices: the owned download completion has no notice channel, so dropped images and gradients are not reported to the user on export.
- stdio DXF writer: circle line width lost, text colour not written, Béziers sampled to polylines, images dropped.
- stdio DWG writer: text height fixed at 1.0, layer colour 7, images dropped.
- PDF export writes text as glyph outlines, so a re-import yields paths, not text.
- No third-party DXF or DWG reader is available as an oracle; those cells have round-trip tests only.
- Every imported document is identified with `DrawingIdentityKind::Svg`; the kind name no longer fits and should become `import`. The SVG leaf now hashes before admission (it refused sources over 64 KiB).
