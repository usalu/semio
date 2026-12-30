# 📤️ generation2d drawing export: fix notes

Paths are relative to `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Command

`exportDocument`, "Export Drawing" / "Zeichnung exportieren", `mod+shift+e`, argument `format` (required, default `svg`).

| id | en | de | file | media type | state |
|---|---|---|---|---|---|
| `svg` | SVG Drawing | SVG-Zeichnung | `drawing.svg` | `image/svg+xml` | offered |

A format is added by one row in `🚪️io/📤️export/🗂️formats/🦀️.rs` (`EXPORT_FORMATS`) plus its `DrawingWriter`, and one row in `✏️editor/📤️svg-file/🧪️tests/🔣️.json`.

## Not offered, and why

| format | waits on |
|---|---|
| json, txt | writers are the generator document (not a drawing) and correct by reading; no `DrawingWriter` row and no Rust verdict yet |
| png | stdio rasterizer never paints text (`stdio/…/🖊️drawing/…/📷️png/…/🦀️.rs`, `DrawNode::Text {}` arm); no clip/gradient/dash in `DrawStyle`; Rust verdict |
| pdf | stdio writer: Helvetica 12 pt for all text, no newlines or text affine, butt/miter hard-coded (`…/📖️pdf/🔖️1.7/✳️any/🦀️.rs` `TEXT_SIZE`, text arm, `SetLineCap`); Rust verdict |
| dxf | stdio writer: ellipses (rx≠ry) collapse, arc `sweep`/`large_arc` ignored, y not flipped, TEXT loses size/rotation and breaks on newlines (audit-io §A1–A5); Rust verdict |

stdio drawing codecs are owned by other agents; line numbers in `generation2d-audit-io.md` may have moved.

## What changed

- SVG (composer row and editor command) is written straight from the kernel scenes: page model `🚪️io/📤️export/📄️page`, writer in the svg serializer leaf. Keeps transforms, linear/radial gradients (userSpaceOnUse), clip, caps, joins, miter limit 10 (canvas), dash, opacity per paint, text family/size/lines; strokes and text widen the page.
- The editor export no longer exports only one projected rectangle: every drawing delivered into an output widget, several and nested, one wire / scene / item per step with progress and cancellation. Rectangle selector, 8 KiB page and retained rectangle writer are deleted.
- Scene import is strict: unknown kinds, malformed points/segments/transform, non-finite numbers, XML-illegal text are refused.
- `semio_drawing_from_scenes` (png/dxf/pdf composer rows) refuses clip, gradient, dash, cap, join and skewed stroke instead of dropping them; stroke width follows the node scale.

## Needed outside these files

- `🚪️io` `export_stdio_kinds` still lists dxf/pdf/png/txt and `🧬️schema/🦀️.rs:221` mirrors it; `🚪️io` still registers png and dxf composer rows. Drop or keep once stdio is verified.
- txt has a serializer but no composer row (audit-io §B15): the row needs a capability claim in `🌀️generation2d/🦀️.rs` `definition()` (not owned), so it was not added.
- Composer exports have no progress or cancellation (audit-io §B20): `ComposerEntry.compose` is one future; needs a framework contract.
- Cargo.lock of the generation2d workspace: `2d-io` gained `semio-framework-2d`; `2d-svg-publication` now depends on `2d-io` only (plus flow and flow-flow).
- stdio `RetainedSvgWriter` has no generation2d user any more.
- SVG references fonts by family; no font is embedded.
- Journeys: command label is now "Export Drawing"; pick format "SVG Drawing"; download `drawing.svg`.

## Verdicts

None. Nothing below has run; no result is a pass.

TypeScript (queued behind the local lock, cancelled before it started):
- `🚪️io/🧪️tests/🖼️svg-page/🟦️.test.ts` (schema, XML, librsvg vs preview painter)
- `✏️editor/📤️svg-file/📥️source/🔎️selector/🧪️tests/🟦️.test.ts`

Rust (fleet attempts for the io unit file were all refused, exit 2):
- `semio-s-artifact-procedural-2d-io`: `🚪️io/🧪️tests/🔬️unit/🦀️.rs`, `🚪️io/🧪️tests/🖼️edited-svg/🦀️.rs`
- `semio-s-artifact-procedural-2d-svg-publication`: `✏️editor/📤️svg-file/📥️source/🔎️selector/🧪️tests/🦀️.rs`
- `semio-s-artifact-procedural-2d-editor`: `✏️editor/📤️svg-file/🧪️tests/🦀️.rs`, command-surface laws
- `semio-s-artifact-procedural-generation2d-pdf-export`: unit (affected by the strict scene import)
- dev composition: `generation2d-example-export`

The SVG page strings in the fixture were derived by hand from the writer; the Rust law is their first comparison.

## Lock files

`🚪️io` Cargo.toml gained `semio-framework-2d`; the svg publication Cargo.toml now depends on `2d-io`. Locks not refreshed (34 stale repo-wide, several not from this work): generation2d, procedural bridge and dev composition among them.

Preview order: `collect_evaluated_drawings` (`🚪️io/📝️text/📸️snapshot`, not owned) visits list keys in object order; the editor export visits them by index.

## SVG page oracle failure (run 20261222T152804173Z, 97 of 2152 painted pixels)

Per element (`generation2d-svg-page-diff.test.ts`, run 20261222T160958554Z): gradient rect with dashed stroke 2/924 (two dash-cap corner pixels, antialiasing), circle 0/668, clipped rect 0/450, radial polygon **95/110**. Defect in the export: it sorted stops given as offsets 1 then 0, while SVG and the painter (`resolvePaint`) never let an offset decrease, so the preview painted it black. The page model now clamps offsets like both (0..1, non-decreasing) instead of sorting or refusing; the fixture gained a page for that rule. Empty clips and zero ellipse radii now paint nothing, as in the painter. Threshold unchanged.

The corrected fixture has not been rendered yet: `🚪️io/🧪️tests/🖼️svg-page/🟦️.test.ts` is in the coordinator's combined batch. The runs listed under "Verdicts" as cancelled predate that batch.
