# panel-gaps (2026-12-23)

`X` as in `implementer-brief.md`. No cargo run: **no Rust below is compiled or tested.**

## 1. Live preview of adjustment-layer edits — done
- The framework already does this for a number input without a commit policy: React (`InputView`) and wgpu (`is_continuous_control`) send `{value, gesture, commit}`, the tool machine overlays the provisional `patchLayers` leaf on every render, release publishes one edit, abort (Escape, `{gesture, abort}`) leaves nothing.
- `✏️editor/📌️panels/🔍️inspection/🎛️parameters`: new `Editor::live`. Adjustment layers: number fields (scalar, balance, curve points) bind `Change` with no `commit`. Filter drafts unchanged (`commit: blur`).
- Fixture `adjustmentField` in `🎛️controls/🧪️tests/🧫️fixtures`, read by the inspection law (renamed to `..._live_controls`).
- To verify in an app: typing previews, Escape drops, Enter or blur writes one history row; that the retained `patchLayers` route accepts the press tag (args carry extra `gesture`, `commit`; the decoder already tolerates extra keys).

## 2. Effect preview and histogram — any image size; no progress or cancel
- Preview: above 2^19 pixels the filter now runs on a nearest-neighbour proxy of at most 2^19 pixels, scaled back to full size and clipped to the selection; blur radius is scaled with it. Up to 2^19 pixels the committed leaf runs as before. Panel note: "Preview at reduced resolution" / "Vorschau in reduzierter Auflösung".
- `filtered_pixels` extracted from `apply-filter` so commit and preview share one kernel route.
- Approximations on the proxy: noise grain is coarser, sharpen looks stronger, a partial selection edge is mixed linearly.
- Still linear in image size per render (not bounded): the full-size copy and compose, the content hash in `painted`, and the composite itself.
- **Not done:** bounded multi-turn steps with progress and cancellation through the retained operation path. The only retained-command precedent that publishes a preview is the paint stroke (`🖌️paint-stroke/🧵️work`, about 46 KB of per-step custody code, publishing to the composite window's transient). A preview or histogram job needs that plus a trigger from a config edit made in another window, a transient field and a new command in shared registries. Writing it without a compiler was judged too likely to break the shared tree. Superseded previews cannot pile up today because each render computes its own.
- Histogram: unchanged. It already reads at most 2^18 sampled pixels at any size, synchronously.

## 3. Draggable curve — not added, numeric point editor kept
`Component` (`🖱️ui/🧬️contract/🧩️component`) is a closed enum without a plot kind; `LineChart` and `Sparkline` elements have only a TUI target. A plot with draggable points means a new variant through builder, limits, accessibility, wire and native receiving, retained reconcile, both renderers and their TypeScript twins (the `Slider` variant alone appears in more than 30 files). That is not a small addition and cannot be checked here. Curve points are now live fields (item 1), so edits show on the canvas while typing.

## Files
- `X/✏️editor/📌️panels/🔍️inspection/{🦀️.rs,🎛️parameters/🦀️.rs,🌈️operations/🦀️.rs,🧪️tests/🎛️selection/🦀️.rs}`
- `X/✏️editor/🎛️controls/{🦀️.rs,🧪️tests/{🦀️.rs,🟦️.ts,🧫️fixtures/🔣️.json}}`
- `X/✏️editor/🫧️draft-preview/{🦀️.rs,📦️packages/🦀️rust/Cargo.toml}` (new dependencies `semio-framework-pixels`, `semio-s-artifact-raster-raster-diff`)
- `X/🧬️schema/🧬️mutations/🌈️apply-filter/🦀️.rs`
- `X/✏️editor/🗣️terminology/🦀️.rs` (`no_preview` → `reduced_preview`)

`🗣️terminology` and `📌️panels/🔍️inspection` were edited with exact unique replacements but without `claim_add`.

## Tests
`bun test X/✏️editor/🎛️controls/🧪️tests/🟦️.ts`: 5 pass, 0 fail (sharp checks sampling, negate and nearest upscale).

## Needed
Offline lock update of the raster workspace, then build and test `raster-editor-controls`, `-draft-preview`, `-panels`, `-mutations-pixels`, `raster-editor`.
