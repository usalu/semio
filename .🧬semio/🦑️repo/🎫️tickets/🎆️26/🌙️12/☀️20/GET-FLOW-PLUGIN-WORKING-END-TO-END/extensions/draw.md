# 🖍️ Flow Draw extension

## State

- 62 operators, each with shared cases and English and German texts.
- TypeScript oracle: 2 tests pass, 0 fail.
- Rust: **never compiled or run** (no builds allowed in this session). Reviewed by reading the called signatures; expect compile errors in the combined run.

## Operators (ids without the `draw.` prefix)

| Group | Count | Operators |
| --- | --- | --- |
| Shapes | 13 | shape.rect, shape.ellipse, shape.circle, shape.line, shape.polygon, shape.star, shape.roundedRect, shape.sector, shape.ring, shape.regularPolygon, shape.grid, shape.arrow, shape.dimension |
| Paths | 13 | path.polyline, path.rect, path.arc, path.quadratic, path.cubic, path.spline, path.svg, path.close, path.reverse, path.offset, path.simplify, path.at, path.divide |
| Style | 3 | style.fill, style.stroke, style.opacity |
| Gradient | 2 | gradient.linear, gradient.radial |
| Transform | 7 | xform.translate, xform.rotate, xform.scale, xform.skew, xform.mirror, xform.matrix, xform.fit |
| Arrange | 5 | arrange.align, arrange.distribute, array.linear, array.polar, array.grid |
| Group | 3 | group.merge, group.named, group.layers |
| Boolean | 4 | bool.union, bool.difference, bool.intersection, bool.xor |
| Clip | 1 | clip.apply |
| Text | 2 | text, text.size |
| Inspect | 7 | inspect.bounds, inspect.area, inspect.perimeter, inspect.contains, inspect.points, inspect.count, inspect.name |
| Export | 2 | export.svg, export.pdf |

Choice controls: stroke cap and join, align horizontal and vertical, distribute axis, text align, font family of text and dimension.

## Tests

- `🧪️tests/🧫️fixtures/🔣️.json`: 188 shared cases over all 62 operators, 62 of them refusals.
- `🧪️tests/🔬️unit/🦀️.rs`: 15 tests (shared cases, description and translation coverage, repeated evaluation does not accumulate drawings, retained group keeps its children, dispose, manifest, bundle, export and boolean-segment errors, rectangle projection).
- `🧪️tests/🔬️extension-guest-standalone/🦀️.rs`: 3 tests.
- `🧪️tests/🔬️oracle/🟦️.ts`: 2 tests (d3-polygon, d3-shape, polygon-clipping, JavaScript runtime). Checks the expectations of accepting cases except exports; refusals and export text are checked by Rust only.

## Files

All under `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/`:

- Changed: `🦀️.rs` (operator table, choice controls, `extension_manifest`, one `flow.extension` topic), `📦️packages/🦀️rust/Cargo.toml` (description), both Rust test files.
- New: `📐️geometry`, `🧰️values`, `🔷️shapes`, `🛤️paths`, `🎨️style`, `🔀️arrange`, `🔤️label`, `🔍️inspect`, `🌐️translations`, `🧪️tests/🧫️fixtures`, `🧪️tests/🔬️oracle`.
- `Cargo.lock` shows a change that this session did not make.

In this ticket: `extensions/draw-kernel-requests.md`, `extensions/draw-fixtures.py` and `extensions/draw-translations.py` (generators of the cases and translations; run from the draw folder).

## Open

- The host never calls `retain_drawing_handles`, so drawings of earlier parameter values stay in the store. Identical evaluations reuse their handle.
- `path.offset` does not remove self-intersections; it refuses when an edge would turn around.
- Area, perimeter, bounds and containment are measured on flattened outlines; text counts as its fallback box.
- A group name lives in the drawing value only: it is not exported to SVG, and booleans, arrays and further grouping drop it.
- Operators are immediate and bounded by size limits (20 000 points, 1 000 copies); none reports progress or can be cancelled midway.
