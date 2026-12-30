# 📤️ generation2d 2D import/export audit (read-only)

🔎️ Scope: `generation2d` io/export (SVG, PNG, PDF, DXF, JSON, TXT), the editor `svg-file` export, the shared `s.stdio.semio/v1/drawing` writers, the `draw` flow extension, the `◻️2d` framework module.
🚫️ Method: code reading only. No builds, no tests run, no git writes. Line numbers are from `grep -n`/`sed` reads. Where a line is approximate it is marked `~`.

Paths below use these short roots:
- `G` = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any`
- `IO` = `G/🚪️io`
- `S` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts`
- `DW` = `S/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export`

## 1. Format matrix

| Format | Declared | Implementation | Refusal | Units / orientation | Precision / escaping | Degenerate input | Round trip | Cancel / progress | Tests / oracle | Verdict |
|---|---|---|---|---|---|---|---|---|---|---|
| SVG 1.1 (composer) | `IO/🦀️.rs:13-14` export kinds; `IO/🦀️.rs:170` composer row | `IO/📤️export/.../🎨️svg/🔖️1.1/✳️any/🦀️.rs` → `DW/.../🎨️svg/🦀️.rs` `encode_svg` | `DW/🦀️.rs` maps errors via `String`; no per-node refusal | viewBox `0 0 w h`, content shifted by frame origin (`drawing_frame` `translation = MARGIN - min`), y-down, correct | `fmt_num` = Rust `f64::to_string` (shortest round-trip, no exponent) `S/🎨️svg/.../attributes/🦀️.rs:4-5`; attrs escaped `xml_escape_attr` `S/📰️xml/.../📸️snapshot/🦀️.rs:578-590`; **text** escapes only `& < > \r` `:554-568`, no XML-1.0 char check; colours `rgba(r,g,b,a)` `DW/🎨️svg/🔖️1.1/✳️any/🦀️.rs:60` (not SVG 1.1 syntax) | NaN/inf: canvas + path/text anchors rejected by `DrawingExtent::include` (`drawing_frame/🦀️.rs`); colour, stroke-width, text-matrix not checked | Multi-line text split into `tspan` (good) | Own codec only; no SVG renderer oracle | Partly right: geometry OK, colour syntax and text-char validity are gaps |
| SVG 1.1 (editor `svg-file`) | `G/✏️editor/📤️svg-file/🧪️tests/🧬️.json` (`exportDocument`, `mod+shift+e`) | `G/✏️editor/📤️svg-file/🧵️work/🦀️.rs:85` → `document/🦀️.rs:21-37` | `UNSUPPORTED` `work/🦀️.rs:20,60`; `TOO_LARGE` `:21`; `NO_DRAWING` `:59` | Only the 4 corners of one projected rectangle | fill dropped (`stroke` only) | non-rect projection refused | none | cancellation checks present (`work/🦀️.rs` `is_cancelled`, `should_yield`) | Tests only check registration/contract (`svg-file/🧪️tests/🦀️.rs:10-41`), not bytes | **Wrong content**: exports a bounding rectangle, not the drawing |
| PNG 1.2 | `IO/🦀️.rs:14` | `DW/📷️png/🔖️1.2/✳️any/🦀️.rs` (own rasterizer, scaled so max edge ≤ 4096) | `Err` on no positive size | top row first, consistent with SVG | 8-bit RGBA, premultiplied accumulation | empty canvas refused by `frame()` | none | none (synchronous) | Good: pixel-coverage tests + **resvg** oracle (`png/.../🧪️tests/🔬️unit/🦀️.rs:109-121`) | Correct for shapes; **text never painted** `:309` (documented lossy) |
| PDF 1.4 | `IO/🦀️.rs:14` (declared), composer only in separate crate `IO/.../📖️pdf/🔖️1.4/✳️any/🦀️.rs` | `DW/📖️pdf/🔖️1.7/✳️any/🦀️.rs` `drawing_to_pdf` | canvas size check `:~85` | y-flip via base `cm` `[1,0,0,-1,0,h]` correct | ops written verbatim | empty → refused upstream | none | none | **hayro** oracle vs rasterizer (`pdf/.../🧪️tests/🔬️unit/🦀️.rs:63-89`) | Geometry right; **text size/transform/newlines wrong** (see §2) |
| DXF R12 | `IO/🦀️.rs:14`; composer `:173` | `DW/🔄️dxf/🔖️r12/✳️any/🦀️.rs` | none beyond `String` errors | **no y-flip** (`collect_entities` starts identity `:~190`); no `$INSUNITS` | `format_f64` Display-based `DxfPrint/...snapshot/🦀️.rs:153-160`; **TEXT value written raw** `:710` (`push_tag`, `:185-190`) | single-point path dropped `:~120` (`points.len() < 2`) | Importer does not flip either (`DW/📥️import/.../🔄️dxf/.../🦀️.rs`) → self-consistent only | none | Own codec round trip only; **no DXF oracle** (`dxf/.../🧪️tests/🔬️unit/🦀️.rs`) | **Multiple wrong results** (§2) |
| JSON | `IO/🦀️.rs:14`; composer `:172` | `IO/📤️export/.../🔣️json/...` → `write_json_pretty` | `Err` on `from_value` | n/a | stdio JSON writer; NaN handling not located (unverified) | n/a | json import is the same codec | none | none in generation2d | Probably fine; not fully verified |
| TXT (DSL) | `IO/🦀️.rs:7` (import), `:14` (export) | `IO/📤️export/.../🔤️txt/...` (`print_dsl`) | n/a | n/a | exact carrier | n/a | `txt_is_the_exact_dsl_carrier` test `IO/🧪️tests/🔬️unit/🦀️.rs:34` | none | Own test | **Promised but unreachable**: no `ComposerEntry` for txt in `entries()` `:168-174` |
| SVG / PDF / PNG (TS `◻️2d` ports) | `◻️2d/🟦️.ts:22-33` (`exportSvg`, `exportPdf`, `exportPng` interfaces) | PNG only: `canvasDrawingPngExportPort` `◻️2d/🟦️.ts:185`; SVG and PDF ports have **no implementation** (repo-wide grep) | none | canvas coordinates (no flip concern) | n/a | `rasterizeDrawingSceneToPng` has no size cap `:134` and no DOM guard `:133` | n/a | n/a | `registerTests1` covers PNG only (`◻️2d/🟦️.ts:264`, `🧪️semio-tech-framework-2d-js/🟦️.ts:34`) | SVG/PDF promised, missing |
| `draw` flow extension | no export declarations (manifest `🧩️component/🔣️.json` lists operators only) | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | Nothing to export here; the export path reads its `projection` dictionary |

Import (generation2d): JSON and TXT only (`IO/🦀️.rs:6-8`). SVG and DXF import exist in `S/.../drawing/.../import` but are not offered by generation2d. That is consistent with the `Lossy` declarations, and the stdio drawing import is out of this audit's scope.

## 2. Gaps ranked

### A. Wrong results (highest first)

1. **DXF ellipses degenerate to a line when `rx != ry`.** `DW/🔄️dxf/🔖️r12/✳️any/🦀️.rs:84-101`: the arc branch only flattens when `(rx - ry).abs() < EPS` and otherwise pushes the endpoint `to`. The generation2d ellipse (`IO/🦀️.rs` `ellipse` closure in `semio_drawing_from_scenes`, ~L200-205) is two arcs between `cx±rx`, so the output is a 3-point polyline on the x axis. Also affects any non-uniformly scaled circle.
2. **DXF arcs ignore `sweep` and `large_arc`.** Same lines `:84-101`: the centre is always chosen on one side (`arc_center`, `:~105-118`) and the angle is always increased (`a1 += TAU`). Arcs with `sweep = false` are drawn on the wrong side. The SVG, PNG and PDF writers do honour the flags.
3. **DXF y is not flipped.** `DW/🔄️dxf/.../🦀️.rs` `collect_entities(&layer.root, &[1,0,0,1,0,0], …)` (serializer body). SVG, PNG and PDF are y-down, so the DXF opens mirrored vertically in CAD relative to the other exports. It is only self-consistent with its own importer.
4. **DXF TEXT loses size, rotation, scale and font.** `DW/🔄️dxf/.../🦀️.rs:150-152`: `DrawNode::Text { value, at, .. }` ignores `metadata` (size, family, affine). Every label gets `height: 1.0` and no rotation.
5. **DXF multi-line text corrupts the file.** A TEXT value containing `\n` or `\r` goes through `push_tag(out, 1, value)` raw (`S/🖋️dxf/.../📸️snapshot/🦀️.rs:710`, `push_tag` `:185-190`). The reader splits on lines, so the group-code stream is broken. The SVG writer handles the same case with `tspan`s.
6. **PDF text ignores drawing text metadata and newlines.** `DW/📖️pdf/🔖️1.7/✳️any/🦀️.rs:28` `TEXT_SIZE = 12.0` fixed; `:145` size and `:147` `ShowText` of the raw value (no line split, no font family, no affine). Labels are wrong size and never rotate; SVG honours size and affine.
7. **Editor `svg-file` export writes only one rectangle.** `G/✏️editor/📤️svg-file/📄️document/🦀️.rs:21-37` (`SvgRectangle::frame` builds 4 corners from `[x,y,w,h]`) fed by `work/🦀️.rs:85` (`view.x, view.y, view.width, view.height`). Fills are dropped, and any non-rectangle projection is refused as `UNSUPPORTED` (`work/🦀️.rs:60`). The menu item "Export Drawing as SVG" therefore does not match the composer SVG export, which writes the whole drawing. Two SVG routes disagree on content.
8. **Canvas frame ignores text extents.** `IO/🦀️.rs` `semio_drawing_from_scenes` (~L289-291): text contributes only its anchor point to `DrawingExtent`. Long labels run past the canvas and are clipped in SVG and PDF.
9. **Silent data loss in the scene importer.** `IO/🦀️.rs`: unknown node kinds `_ => continue` (`:272`); malformed polygon points `filter_map` (`:241`); malformed path segments `filter_map` (`:249`); a transform that is not 6 numbers becomes identity silently (`:221`). These should refuse, not drop.
10. **Stroke width is not scaled by the node transform.** `IO/🦀️.rs:226` (`stroke_width = number(s,"width")`) while geometry is transformed (`transformed_segments`). Scaled shapes get the unscaled stroke in SVG, PNG and PDF. Needs a check against the flow kernel's own render semantics before changing; marked probable.
11. **Colours, opacity and stroke width are not validated.** The `colour` closure in `semio_drawing_from_scenes` (~L208-214) casts to `f32` without `is_finite`. A NaN colour yields `rgba(NaN,…)` in SVG and NaN in PDF/PNG.
12. **SVG colour syntax is not SVG 1.1.** `DW/🎨️svg/🔖️1.1/✳️any/🦀️.rs:59-60` writes `rgba(...)`, which is CSS3 colour. Browsers accept it; strict SVG 1.1 consumers may not. The module doc at `:11` says it "matches the import leaf's parser", so this is a deliberate choice that should be recorded.
13. **TS `rasterizeSvgMarkupToPngDataUrl` returns an empty image when there is no DOM.** `◻️2d/🟦️.ts:193-194` returns `data:image/png;base64,` (valid-looking, no payload). Silent wrong result.
14. **Doc drift in the SVG leaf.** `DW/🎨️svg/🔖️1.1/✳️any/🦀️.rs:11` says only `layers[0]` is flattened, but the serializer maps over all layers (`layer_groups`). Behaviour is correct; the comment is wrong.

### B. Promised but missing

15. **txt export is declared and implemented but unreachable.** `IO/🦀️.rs:14` lists `stdio.txt`; the serializer exists under `IO/📤️export/.../🔤️txt`; `entries()` `:168-174` has no txt row.
16. **pdf is declared without its composer.** `IO/🦀️.rs:14` lists `stdio.pdf`, but the composer only exists in the separate crate (`IO/.../📖️pdf/🔖️1.4/✳️any/🦀️.rs:34-50`, `declaration()`). A composition root that omits it still advertises pdf.
17. **TS `exportSvg` and `exportPdf` are interface-only.** `◻️2d/🟦️.ts:22-29`; no implementation anywhere in `✏️s` or `🧰️framework`.
18. **Text is not rendered in PNG.** `DW/📷️png/.../🦀️.rs:309`. Documented as lossy, but the declared PNG export of any labelled drawing silently lacks its labels.
19. **Images are dropped in DXF and PDF** (documented). DXF drops them at `DW/🔄️dxf/.../🦀️.rs:154`; PDF at its `Image` arm.
20. **No cancellation or progress on the composer exports.** `IO/🦀️.rs:120-160` (`compose_export_*`) runs evaluation (`generation2d_drawing` → `evaluate_with_seeds`) and rasterization synchronously inside `Box::pin(async move …)`. Only the editor `svg-file` path uses `StepContext` checks. Violates the progress and cancellation rule for expensive operations (PNG up to 4096²).

### C. Useful

21. **No third-party oracle for SVG or DXF.** SVG tests only round-trip through its own codec (`S/.../🎨️svg/🔖️1.1/✳️any/🧪️tests/🔬️unit/🦀️.rs`); DXF only round-trips through its own reader and writer (`dxf/.../🧪️tests/🔬️unit/🦀️.rs:28-55`). Add an SVG renderer comparison (the PNG test already uses resvg) and a DXF reader (for example ezdxf) comparison.
22. **generation2d has no unit tests for the SVG, DXF, PNG or JSON serializers.** Its unit tests are `IO/🧪️tests/🔬️unit/🦀️.rs` (scene transform, refusal, txt carrier, builder, analyzer). The SVG path is covered only by the committed-edit composer test (`IO/🧪️tests/🖼️edited-svg/🦀️.rs`).
23. **Editor svg-file tests assert contract only.** `G/✏️editor/📤️svg-file/🧪️tests/🦀️.rs:10-41` checks registration, labels and chord, never bytes.
24. **Units are undeclared.** SVG width and height are unitless (px implied); DXF has only `$ACADVER` (`DW/🔄️dxf/.../🦀️.rs` `header_vars`), no `$INSUNITS`; PDF uses 1 unit = 1 pt; PNG 1 px per unit (scaled down past 4096). Declare the unit in each capability descriptor.
25. **Escaping is right for attributes**, wrong for text: `xml_escape_attr` covers `& < " \t \n \r` (`S/📰️xml/.../🦀️.rs:578-590`); `xml_escape_text` (`:554-568`) does not reject XML-illegal control characters. Add a validation step to `xml_document_to_text_checked`.
26. **DXF text has no escaping or newline handling** (see A5).
27. **Degenerate inputs refuse consistently.** No positive-size canvas (`DW/📷️png/.../🦀️.rs:317-318`, `pdf/.../🦀️.rs:~85`) and no extent (`drawing_frame/🦀️.rs:` `"the document evaluates to no drawing"`) both refuse. Good; keep.
28. **Precision.** Rust shortest round-trip formatting is used everywhere (`fmt_num`, `format_f64`). Good; no rounding loss.
29. **Round-trip fidelity by declaration.** svg, dxf, png and pdf are `IoFidelity::Lossy` (module docs). json and txt are exact. Consistent with the declarations.

## 3. Not verified (out of reach by reading)

- The stdio JSON writer (`write_json_pretty`) was not located, so NaN and escaping behaviour for JSON is unverified.
- PDF string encoding of non-WinAnsi characters (`PdfTextString::text`) was not located.
- The `RectangleView` type (flow kernel) was not located; its field names are taken from its use in `svg-file/🧵️work/🦀️.rs:85`.
- Flow kernel `render_scene_json` colour channel range (0..1 vs 0..255) is assumed 0..1 by `colour`; not confirmed.
- No test was run, so every claim here is from reading, not from execution.
