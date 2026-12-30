# 🖌️ Brush dynamics r2, 2026-12-27

**State: one patch, Rust uncompiled, live source not edited, no cargo run.** 101 files. No `tsc`, no `repo` run, no browser run. Replaces `features-brush-2026-12-27.patch` (do not apply r1).

- Patch: `features-brush-2026-12-27.r2.patch`, SHA-256 `9198dd5866765524cd04ed920a00aeec9b0b93c43fd21de9177196b5d75cdd9b`.
- Base: candidate stack with the eyedropper variant (features-d included), then this after `mask-inverse`:
  `python3 integrate.py --eyedropper --with features-brush-2026-12-27.r2.patch@mask-inverse.patch`
- Checked: applies with `-F0 -E`, 0 parse failures, with d2 (314 files), without d2, and with `port-rust-d2.r2` after it.
- Shadow: `~/raster-features-brush/{base,new}`.

## Command counts (not edited; for stack-fixups)

- New commands: **0**. New `setPaintTool` names only.
- New keybindings: **+2** (`.` and `,`, both `setPaintTool brushPresetStep`).
- Tool options: brush, eraser and pencil **+15** `setPaintTool` controls each (`tool-options.json` is updated in the patch).
- New fault-notice codes: **+2** (`raster.paint.pen-invalid`, `raster.paint.dynamics-invalid`).
- `paint-stroke` `x-semio-inverse-rows`: 5 → 12. One new committed case `🖋️stamps` in `🔣️.cases.json`.

## Changed since r1

1. **Speed.** The kernel paints stamps quantised to a grid (radius and centre ¼, ½ or 1 px by size, roundness 1/64, axis 1/32), so cached masks equal the analytic coverage to the bit (tested). Preview dabs are batched into 64 px cells, each changed pixel written once; React spends at most 6 ms a frame and carries the rest. The guest no longer repaints a preview for a stamped stroke at all; the host's wet stroke is the preview.
2. **Long strokes** are no longer refused at 16,384 points. They are authored as kept points (`add-layer-asset`), one painting leaf and their removal, in one edit. Up to 131,072 points, the same limit as plain strokes.
3. **Pen pressure** changes nothing by default; only presets or the options turn it on. A mouse law compares bytes recorded from the unchanged TypeScript stroke law.
4. **wgpu:** pen tilt; coalesced pen samples travel as a bounded `trail` on the pointer move and are dispatched one by one. Mouse moves are unchanged on the wire.
5. **Picture tips** from the pixel selection (“Use selection as tip”), preset names and delete in the React strip, `.` and `,` step presets. The unmounted `🔭️view/🖊️brush-presets` module is deleted.
6. **Oracle.** `paint-stroke/🧪️tests/🐍️.py` computes the `🖋️stamps` quintet with its own stamper and compositor; the Rust print law reads the same files.

## Timing at size 200, 4000 × 3000 layer

TypeScript live preview, 40 px a move, 60 moves, release build running (load average about 9). Canvas upload (`putImageData`) and compositing are **not** included. Rust not timed.

| Brush | All dabs median / p95 | Within one frame median / p95 | Moves that carried over |
|---|---|---|---|
| round | 0.4 / 1.9 ms | 0.4 / 1.9 ms | 0 |
| spacing 5 %, flow 20 % | 0.9 / 2.0 | 0.9 / 2.0 | 0 |
| chalk | 1.0 / 8.8 | 1.0 / 6.3 | 4 of 60 |
| radial 8 | 3.3 / 5.9 | 3.3 / 5.9 | 1 |
| radial 32 | 5.1 / 17.1 | 5.1 / 6.8 | 26 |
| round, varying pen pressure | 0.5 / 1.6 | 0.5 / 1.6 | 0 |
| radial 8, varying pen pressure | 1.6 / 3.6 | 1.6 / 3.6 | 1 |

(r1 p95: chalk 20.6, radial 8 20.5.) A round dab still visits 203 × 203 = 41 k pixels. Pushing the dabs itself is outside the 6 ms cap.

## Missing or unproven

- **wgpu carry-over has no redraw request.** A picture paints up to 2 M mask texels; anything beyond waits for the next render, which only another event causes. Size 200 radial 32 at 40–50 px a move stays below that.
- **wgpu trail is unproven:** whether the renderer's event queue coalesces the dispatched moves again, and its queue capacity, were not checked. The input-wire JSON fixture has no trail row. Native winit was not examined.
- wgpu has no preset previews and no name field. The tool-options preset list has no pictures.
- No bitmap import from a file: import it as a layer, select, “Use selection as tip”. At most 256 different picture tips per process; each adds about 1.4 KiB to a stroke leaf and a preset.
- A stamped stroke streamed without a host preview (an agent) shows only at commit. Keyboard strokes show plain until commit.
- Long stamped strokes: the retained pixel job assembles the kept points in one step; grants for it, the carrier rows and the stamp buffer are untested. At most 524,288 stamps (copies included); beyond that the stroke is refused.
- Binding `,` and `.` may collide with laws that list keybindings.
- The Python oracle covers round tips and pressure-to-size; symmetry, scatter, tilt and picture tips are covered by the TypeScript kernel tests (librsvg, sharp) only. How `repo` runs `🐍️.py` is not registered.
- Stamped pixels differ from r1 (quantisation); no released data exists.

## Shared files

`features-style-2026-12-27.r2` and `features-lut` did **not** apply on the candidate at the position tried, so they were not stacked; they share 22 and 8 files with this patch, `engine-tiles` 1.

48 files shared with other stack patches (`S/` = raster `✳️any/`, `Host/` = raster retained host, `R/` = renderer engine, `FM/` = framework modules):

- `S/✏️editor/🎚️config/🖌️paint-tools/🦀️.rs` — a, d.r2, eyedropper
- `S/✏️editor/🎚️config/🖌️paint-tools/🧬️schema/🔣️.json` — a, d.r2, eyedropper
- `S/✏️editor/🎚️config/🦀️.rs` — b.r2, style.r2
- `S/✏️editor/🎚️config/🧪️tests/🔬️unit/🟦️.ts` — a, d.r2, eyedropper, style.r2
- `S/✏️editor/🎚️config/🧬️schema/🔗️.graphql` — a, d.r2, eyedropper, style.r2
- `S/✏️editor/🎚️config/🧬️schema/🔣️.json` — a, d.r2, b.r2, eyedropper, style.r2, lut
- `S/✏️editor/🎚️config/🧬️schema/🛰️.proto` — a, d.r2, eyedropper, style.r2
- `S/✏️editor/🎚️config/🧬️schema/🟦️.ts` — a, d.r2, eyedropper, style.r2
- `S/✏️editor/🎭️modes/✏️edit/🛠️tools/🌈️paint-tools/🦀️.rs` — eyedropper
- `S/✏️editor/🎭️modes/✏️edit/🧪️tests/🧫️fixtures/tool-options.json` — c, d.r2, eyedropper
- `S/✏️editor/🎮️commands/🖌️set-paint-tool/🦀️.rs` — a, d.r2, eyedropper
- `S/✏️editor/🔌️app-assembly/🦀️.rs` — a, c, b.r2, style.r2
- `S/✏️editor/🖥️app/🦀️.rs` — a, c, d.r2, b.r2, port-rust-d2, port-rust-d2.r2, style.r2, lut
- `S/✏️editor/🗣️terminology/🦀️.rs` — a, d.r2, b.r2, eyedropper, style.r2, lut
- `S/✏️editor/🧪️tests/🔬️unit/🔁️wire-and-action-bridge-laws/🦀️.rs` — a, c, b.r2, stack-fixups-eyedropper, style.r2, lut
- `S/✏️editor/🧰️scene-helpers/🦀️.rs` — eyedropper
- `S/🚪️io/💾️binary/🧬️mutations/borrowed.rs` — c, style.r2
- `S/🚪️io/💾️binary/🧬️mutations/original.rs` — c
- `S/🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs` — style.r2
- `S/🚪️io/📝️text/🧬️mutations/📖️.grammar.semio` — c, style.r2
- `S/🚪️io/📝️text/🧬️mutations/🦀️.rs` — c, style.r2
- `S/🧬️schema/📢️fault-notices/🦀️.rs` — port-rust-core, a, b.r2, style.r2, lut
- `S/🧬️schema/🧬️mutations/🔗️.graphql` — c, style.r2
- `S/🧬️schema/🧬️mutations/🛰️.proto` — c, style.r2
- `S/🧬️schema/🧬️mutations/🟦️.ts` — c, b.r2, style.r2, lut
- `S/🧬️schema/🧬️mutations/🦀️.rs` — c, style.r2, lut
- `S/🧬️schema/🧬️mutations/🧪️tests/🧪️stroke-history/🦀️.rs` — style.r2
- `Host/🔲️pixel-compute/🦀️.rs` — a, c, b.r2
- `Host/🧪️tests/stroke-performance.rs` — style.r2
- `FM/🔲️pixels/✍️editing/🦀️.rs` — c
- `FM/🔲️pixels/🖌️brush-tip/🟦️.ts` — b.r2
- `FM/🔲️pixels/🖌️brush-tip/🦀️.rs` — b.r2
- `FM/🔲️pixels/🖌️brush-tip/🧪️tests/🟦️.ts` — b.r2
- `FM/🔲️pixels/🖌️brush-tip/🧪️tests/🦀️.rs` — b.r2
- `FM/🔲️pixels/🖌️brush-tip/🧪️tests/🧫️fixtures/🔣️.json` — b.r2
- `FM/🔲️pixels/🪄️materialize/🌿️value/🦀️.rs` — b.r2, lut
- `FM/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🎨️paint2d-scene/🎚️editing/🧬️schema/🔣️.json` — eyedropper, stack-fixups-eyedropper
- `FM/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🎨️paint2d-scene/🦀️.rs` — eyedropper, stack-fixups-eyedropper
- `FM/🖱️ui/🎬️scene/📄️documents/🟦️.ts` — eyedropper, stack-fixups-eyedropper
- `FM/🖱️ui/🎬️scene/🧪️tests/🧫️fixtures/🎚️paint2d-editing/🔣️.json` — eyedropper
- `FM/🗺️surface/🎨️paint/✍️gesture/🦀️.rs` — c
- `FM/🗺️surface/🎨️paint/🖥️raster-host/🦀️.rs` — c, eyedropper, style.r2, engine-tiles
- `FM/🗺️surface/🎨️paint/🧬️model/🦀️.rs` — c
- `R/🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🖌️paint2d/🦀️.rs` — c
- `R/🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🧩️engine-surface-attach/🖌️paint-editor-and-composite/🦀️.rs` — eyedropper
- `R/🧱️elements/🖌️Paint2dHost/✍️editing/📮️resend/🟦️.ts` — port-ui
- `R/🧱️elements/🖌️Paint2dHost/✍️editing/🖌️tools/🟦️.ts` — port-ui, eyedropper
- `R/🧱️elements/🖌️Paint2dHost/✍️editing/🟦️.tsx` — port-ui, eyedropper

39 of the 101 files are under `🧰️framework`.

## Ran

`node` 24 with a `bun:test` shim: brush-tip 8/8, live stroke 20/20, presets 2/2, preset strip 1/1, mouse law 1/1, pen trail 2/2, paint tools 26/26 and resend 5/5 (r1 run), the Python oracle. The config unit test does not load here (`ajv`). `rustfmt`, `esbuild`, JSON and Python parse on every changed file.

## Run after the release build

```sh
C="repo cargo --store=shared --configuration=prototype --"
RA="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml"
$C check --manifest-path Cargo.toml -p semio-framework-pixels -p semio-framework-surface-paint --tests
$C check --manifest-path "$RA" -p semio-s-artifact-raster-raster-editor -p semio-s-artifact-raster-raster-host -p semio-s-artifact-raster-raster-io --tests
$C test --manifest-path Cargo.toml -p semio-framework-pixels --lib brush_tip
$C test --manifest-path Cargo.toml -p semio-framework-surface-paint --lib
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-mutations-pixels-tests --lib paint_stroke
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-stroke-history-tests --lib
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-command-tests --lib
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-editor-wire-tests --lib
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-editor-tests --lib
python3 "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🖌️paint-stroke/🧪️tests/🐍️.py"
```

Also check the wgpu renderer crates (scene-state, input-wire, browser-worker, engine canvas), the scene crate, the input-wire Rust and TS tests, and the TypeScript tests above under `bun`.
