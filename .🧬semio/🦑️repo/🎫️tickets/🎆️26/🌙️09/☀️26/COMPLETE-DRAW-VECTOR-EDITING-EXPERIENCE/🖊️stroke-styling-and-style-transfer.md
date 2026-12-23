# Stroke styling and style transfer

## Failures and open risks

- Nothing is verified. Rust was never compiled (`repo cargo` refused: installed repo older than the checkout; reinstall failed). No TypeScript test or typecheck completed (test hold; both fleet calls refused with `no-cut`; the one local SQLite run ended with exit 75, i.e. did not run). Every test listed here is **written, not run**; JSON fixtures were parsed, nothing more.
- Drag preview: aligned strokes get at most 20 000 decoration steps per frame (paths up to 512 segments). The number is a guess, not measured. Beyond it the preview is the centred stroke plus arrowheads.
- Arrowheads of contours containing arcs are not previewed during a drag without alignment.
- No SQLite or host-digest test for the new fields was added.

## What a user can do (once it builds)

- Properties panel: miter limit, dash offset, stroke alignment (centre, inside, outside), start and end arrowhead (none, arrow, triangle, circle, square, bar); EN and DE; multi-selection.
- Alignment applies to closed contours; open contours stay centred. Arrowheads apply to open contours only, sized in stroke widths.
- Eyedropper (`i`): a press on a layer gives its fill and stroke to the unlocked selected layers in one undo step.
- Copy style / paste style (`mod+alt+c`, `mod+alt+v`): fill, stroke, opacity, blend mode; kept in the window's ephemeral state (not shared between windows, not the system clipboard).
- SVG import keeps `stroke-miterlimit` and `stroke-dashoffset`.

## How it is rendered

- Miter limit and dash offset are native on every surface (SVG attributes, canvas, picking, PNG, PDF).
- Alignment and arrowheads are resolved in a `decorating` phase of the vector job (Rust `DocumentDecorationJob`, TypeScript twin of the same name): granted steps, progress (nodes of total), cancellable, retained owners. The layer keeps geometry and fill; a second node with the same id paints the outline as a fill, so canvas, picking, PNG, PDF, SVG, DXF and DWG need no special case. Plans without decoration skip the phase.
- While path points are dragged, the cached undecorated node is translated; arrowheads come from its control polygon, alignment is re-resolved within the step budget.

## PDF bytes

No committed fixture in draw holds stroke operators (the PDF laws compare pixels and equality across grants), so no expected bytes had to change. The writer change against the previous output, derived from PDF 1.4 graphics-state operators:

- `{limit} M` after `j` when the join is miter: `M` sets the miter limit and PDF's default is 10, while the model default is 4; without it viewers draw longer miters than canvas and SVG. Bevel and round joins ignore the limit, so none is written.
- `[dashes] {phase} d`: the phase was always 0; it now carries the dash offset reduced into `[0, 2 * sum(dashes))`, because a PDF dash phase must not be negative and twice the sum is a period for odd and even patterns.

New shared vectors: `🚪️io/📤️export/🧵️serializers/🧪️tests/🧫️fixtures/✒️stroke-operators` (PDF bytes, SVG attributes, pixels), asserted by both Rust writer tests and `🧵️serializers/🧪️tests/✒️stroke-operators/🟦️.ts` (PDFium and Sharp).

## Files (under `…/✳️any/`)

- Schema: `🧬️schema/{🦀️.rs,🖊️stroke,🧬️mutations,✅️validation,🔣️.json,🟦️.ts,🔗️.graphql,🛰️.proto}`, `🚪️io/{📝️text,🪶️sqlite,📥️import}`, host digest, clipboard encoder, layout plugin interchange.
- Rendering: `scene/{🎀️decoration,📋️prepare,👁️view,🎨️paint,🔑️keys}`, `geometry/{🎯️picking,📷️raster}`, SVG and PDF writers, both canvas windows.
- Editor: properties panel, terminology, manifest, bounded commands, proof catalogs, gesture owners, drawing session, commands `🖌️style-transfer`, `📋️copy-style`, `🖨️paste-style`, window transient (`styleClipboard`), utility lists.
- Tests: `scene/🎀️decoration/🧪️tests` (vectors, plan jobs, preview), `🎮️commands/🖌️style-transfer/🧪️tests` (incl. the eyedropper gesture law in `✏️editor/🧪️tests/🔬️unit/✋️gesture-laws`), updated fixtures (panel selection, utilities, window transient) and command-law list.

## For outline stroke (path operations)

`scene/🎀️decoration/🦀️.rs`: `DecorationJob::new(segments, transform, fill_rule, stroke)` with `advance(work, effect) -> Result<bool>`, `result()`, `into_retirement()`; `decorated_outline(..)` is the blocking wrapper. Rings are local coordinates under the nonzero rule; undecorated strokes are accepted.
