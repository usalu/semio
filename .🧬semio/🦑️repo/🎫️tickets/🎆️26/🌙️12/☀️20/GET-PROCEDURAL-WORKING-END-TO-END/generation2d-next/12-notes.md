# 📥️ 12: SVG import into the semio drawing (patch only)

Patch: `12-svg-import.patch` (`patch -p1`), position: after `2d:10-style-operators` (it rewrites the importer that 01 and 10 extend, and uses `DrawPaint.fillRule` from 10).

## Which import paths exist
- `🧿️semio/…/🖊️drawing/🚪️io/📥️import` is the only SVG route into a semio drawing: `decode_drawing` and the `SemioDrawingFromSvg` composer row. The semio drawing editor has no SVG import of its own, so there is no stepped or retained path to change.
- `🖍️draw/…/📄️document` is the retained importer of the `s.draw.drawing` artifact (another model). Not touched.

## Content
- The importer walks the XML tree itself instead of the typed `SvgElement` view, which refused a whole file for one length like `10px` or `50%` and dropped `<a>`, `use`, `clipPath` and shape `transform`s.
- Kept: inheritance from any ancestor, `currentColor`, all named colours, hex 3/4/6/8, `rgb()`/`hsl()`, simple style sheet selectors, linear and radial gradients (both units, `gradientTransform`, `href` chains), clip paths (groups, box units, `transform`, nested viewports), fill rule, group and shape opacity, transforms including skew, `viewBox` offset, units and percentages, `use`/`symbol`/nested `svg`/`switch`/`a`, rounded rectangles, dash offset.
- Adjusted or left out: one `import.<key>` notice per kind, en and de (`✳️any/🧫️fixtures/📣️.json`).
- Refused only: text that is no XML, or no `svg` root.
- API: `decode_drawing` now returns `Noticed<SemioDrawingSnapshot>`. New `drawing_from_svg_text` / `drawing_from_svg_node`.
- Framework: `ArtifactDeserializer::deserialize_noticed` (default: no notices); the composer entry turns notices into warning diagnostics.
- New dev dependency `resvg` of the drawing import crate (already in the workspace).

## Verified
- Stack with 00…10 and this patch applies with `patch -p1 -F0` on a scratch copy. Added as `2d:12-svg-import` to `apply-all.sh`; its `--check` dry run passed with 74 patches (2026-12-23).
- The importer was compiled with `rustc` (repo toolchain) against hand-written stand-ins for its dependency types and run on all 17 fixture cases: geometry, paint, clips and notices match the fixture. The reviewed export fixture `input.svg` imports as before. Edge inputs (loops, zero scale, unbalanced CSS, infinite numbers) do not panic. This is not a build of the real crates.
- Not compiled or run: the real crates, the unit test file, the usvg comparison (usvg 0.45 calls written without its sources), `decode_drawing`, the composer change. Changed Rust files parse with `rustfmt`.

## To run after applying
- Unit tests of the SVG importer (includes the usvg comparison), stdio semio drawing export tests, DXF and DWG serializer tests.
- Type-check `semio-plugin` and one composer consumer (raster or gis bridge).
- Lock files: `resvg` edge of `semio-s-artifact-stdio-semio-drawing-import` (same refresh as follow-up 1).

## Open
- Import is one synchronous call without progress or cancellation, as before; only `use` expansion is bounded (100 000 elements).
- The SVG snapshot codec itself still refuses some attribute values (`transform="bogus(1)"`, `opacity="much"`), so the composer route (typed snapshot) fails there while `decode_drawing` reads the file.
- Text (runs, font inheritance, anchors) has no fixture case (usvg needs fonts); covered by reading only.
- `notice` params carry the first subject only.
- The named colour table repeats the one in the draw plugin; a shared CSS colour module would remove both.
- DXF/DWG export of clips and gradients is unchanged (reported by the writers).

## Review against the real types (2026-12-23)
- Read on a scratch copy of the stack (all 78 listed patches, then this one, `patch -p1 -F0`): trait, `Diagnostic`, `Noticed`, snapshot, XML and SVG codec signatures, every `ArtifactDeserializer` implementor (the default method breaks none; only `SemioDrawingFromSvg` overrides it), every `decode_drawing` caller (all take `.value`), `resvg` in the semio workspace. No compile error found. Still not built.
- usvg calls checked against docs.rs 0.45.1 for `Path`, `Group`, `ClipPath`, `RadialGradient`; the sources are not on this machine.
- Fixed: a leading UTF-8 byte order mark refused the file; `drawing_from_svg_text` now strips it (asserted in `only_text_without_a_drawing_is_refused`).
- Not fixed here: the composer route still fails on values the SVG snapshot codec refuses. That codec is `🎨️svg/…/🚪️io/📝️text/📸️snapshot/🧮️attributes`, outside this patch.
- Correction to "Verified": `generation3d-next/apply-all.sh` does not list `2d:12-svg-import`; add it after `2d:10-style-operators` (the script was left untouched by this review).
