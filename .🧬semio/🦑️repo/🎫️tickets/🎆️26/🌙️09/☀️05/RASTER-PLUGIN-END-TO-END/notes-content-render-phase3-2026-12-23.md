# Editable layer content and its renderer (phase 3)

## New
- `X/🧬️schema/🔤️content` (`semio-s-artifact-raster-raster-content`): `RasterLayerContent` with Rust, TypeScript, JSON schema, GraphQL and proto leaves, bounds and `RasterContentFault` codes.
- `X/🖼️content-render` (`semio-s-artifact-raster-raster-content-render`): `RasterContentRenderJob`, `render_raster_content`.
- Shared vectors `X/🖼️content-render/🧪️tests/🧫️fixtures/🔣️.json` (9 shapes, 4 texts, 13 refusals), read by both Rust crates and the bun test.

## Shared files edited
- raster `Cargo.toml`: two members and two workspace dependencies.
- `🧬️schema/📢️fault-notices/🦀️.rs`: 15 `raster.content.*` notices (EN/DE).
- `🧪️tests/🧫️fixtures/📢️fault-notices/🔣️.json`: `raster.content.incomplete` and `raster.content.render-failed` classified internal.
- `📋️build-owners.json` untouched: neighbouring raster library crates have no entry there.

## Behaviour
- Weight is 400 only (the only shipped weight); italic only for Libertinus Serif. Noto Emoji is also the fallback of every family.
- Text: layer origin is the anchor (start, centre or end of each line without box; left edge of the box with one), y 0 is the top of the first line, first baseline at `size`. Line advance `size * lineHeight`. Same paragraph engine, fonts and line breaking as the drawing plugin. No letter spacing.
- Shapes: fill nonzero, stroke centred, butt caps, miter limit 4, stroke over fill. A line ignores fill.
- Output is straight-alpha RGBA8, tight around the covered geometry, with the integer offset of its top-left pixel from the layer origin.
- Admitted Unicode data and fonts are cached per process after the first text render.
- The job holds no retirement cursor; dropping it releases it, as the drawing draft layout drops the same framework cursors.

## Verified
- `bun test ./…/🖼️content-render/🧪️tests/🟦️.ts`: 4 pass, 0 fail (Ajv, the TypeScript twin, sharp shapes, opentype.js + sharp text).
- Fault-notice test: 5 pass, 2 fail, on entries not from this work: unclassified `raster-canvas-origin`, `raster-canvas-extent`, `raster-guide-count`, `raster-guide-position`; declared but unwritten `raster.stack.adjustment-unsupported`, `mutation.apply.parameter-type`. No `raster.content.*` entry is listed.

## Not verified
- Nothing was compiled or run in Rust. The Rust tests, and whether the renderer matches the sharp/opentype expectations within tolerance, are open.
- The GraphQL and proto leaves were not checked by any tool.
- Emoji text has no oracle vector.

## For the integrator
- Embed as `#[dsl(statements, block)] content: Option<RasterLayerContent>` in the pixel node.
- The new crates have no `Cargo.lock` entries yet: run the workspace update named in `implementer-brief-3.md`.
