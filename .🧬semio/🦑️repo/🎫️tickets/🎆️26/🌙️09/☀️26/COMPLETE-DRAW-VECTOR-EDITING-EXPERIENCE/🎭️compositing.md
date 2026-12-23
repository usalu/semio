# 🎭️ Compositing package

## Not done
- No Rust is compiled and no TypeScript is typechecked or run. The fleet test call was refused (`no-cut`).
- Canvas (React and wgpu) and PNG do not render clip, alpha or luminance masks, layer blur or drop shadow. So "Make clipping mask" changes the document but nothing visibly.
- Picking and bounds ignore masks.
- SVG and PDF export: no clipPath, mask or filter output, and no PDF raster fallback. Conic and pattern fills fail the export with a message (previously a panic in Rust). Gradient stroke paint is exported by the Rust SVG writer only; PDF exports the solid stroke colour.
- The TypeScript scene plan copy (`🗺️plan-model/🎟️owned`, `📋️prepare/📋️copy`) drops stroke paint and does not copy conic or pattern fields, so the TypeScript SVG writer still emits a solid stroke and the importer's `roundTrip` rows for gradient strokes will fail.
- SVG import mapping of clip-path, mask, filter and pattern (the import agent owns the reader).
- No blur cache, no chunked blur, no live preview while dragging a value (values apply on commit).
- Inspector has no control to choose a pattern image.
- The panel eligibility list and context menu do not offer the clipping commands.

## Written
- Schema: compositing (mask, blur, shadow), conic and pattern fills, stroke paint, text path (`replace-text-path`), Libertinus Serif and italic, with Rust, TypeScript, JSON, SQLite, clipboard and text-grammar mirrors. Schema ownership has since passed to another agent.
- Paint sampling and path raster for conic, pattern and stroke paint (scene raster).
- Commands `makeClippingMask` (mod+7) and `releaseClippingMask` (mod+alt+7) as `editSelection` operations, EN and DE.
- Inspector rows, EN and DE: layer blur, drop shadow (colour, opacity, offset, blur), group mask mode, italic, conic and pattern fill kinds.

## Known defect sent to the schema owner
Four mutation twins under `🎨️style` import `✳️any` with one `../` too many.

## Test files to run (written, not run)
- `…/✏️editor/🎮️commands/🎛️edit-selection/🎭️clipping-mask/🧪️tests/🔬️unit/🟦️.ts`
- `…/🎨️style/🧬️schema/🧬️mutations/🧵️replace-text-path/🧪️tests/🔬️unit/🟦️.ts`
- `…/✳️any/🧬️schema/✅️validation/🧪️tests.ts`
- `…/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts`
- the draw Rust tests once `repo cargo` works
