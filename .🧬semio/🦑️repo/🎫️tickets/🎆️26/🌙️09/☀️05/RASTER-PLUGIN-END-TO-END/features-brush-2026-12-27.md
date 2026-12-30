# 🖌️ Brush dynamics, 2026-12-27

**State: one patch, Rust uncompiled, live source not edited, no cargo run.** 79 files. No `tsc`, no `repo` run, no browser run.

- Patch: `features-brush-2026-12-27.patch`, SHA-256 `fb2d0b9d65c9c951e678fb101f7881d1edee77afd856d0468031336837f59ab0`.
- Stack: `port-rust-core`, `features-a`, `features-c`, `port-rust-d2`, `features-b-2026-12-27.r2`, `port-ui`, then this. `patch -F0 --dry-run` is clean on that stack, both without and with `features-style` applied first.
- Shadow: `~/raster-features-brush/{base,new}` (`stack.sh` builds base, `verify.sh` repeats both dry-runs).

```sh
cd /Users/ueli/Documents/semio && T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END"
for p in port-rust-core features-a-2026-12-27 features-c-2026-12-27 port-rust-d2 features-b-2026-12-27.r2 port-ui-2026-12-27 features-brush-2026-12-27; do patch -p1 -F0 --no-backup-if-mismatch < "$T/$p.patch" || break; done
# one line that would conflict with features-style, so it is not in the patch:
sed -i '' 's/magicContiguous:true/&,brushDynamics:"",brushPresets:""/' "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧪️tests/🔬️unit/🟦️.ts"
```

## Done (in the patch, Rust unproven)

- Kernel `pixels/🖌️brush-tip` (Rust and TS): round, square, diamond and two procedural bitmap tips (chalk, spatter), roundness, angle, spacing, flow, scatter, pressure to size, opacity and flow, tilt, symmetry (vertical, horizontal, both, radial 2–32), stabiliser, incremental stamping.
- Engine: `PixelOperation::Stamped` through the same resumable, cancellable `StrokeSweep` as plain strokes.
- Stroke leaf: optional `dynamics` (text, ≤128 chars) and `pen` (base64, 4 chars a point); JSON, proto, GraphQL, TS, text and binary codecs; invariants; fingerprint; exact undo through the existing region inverse. A plain brush without a pen stores neither and paints as before.
- Editor: `paintStroke` takes `pen`; retained work and window transient carry it; settings through `setPaintTool`; tool options (en, de) for brush, eraser, pencil; 8 built-in presets plus save and delete.
- React host: coalesced pointer events, pen pressure and tilt (none for mouse or touch), stabiliser, stamped wet-stroke preview, preset strip with rendered previews.
- wgpu host: pen pressure, stabiliser, stamped wet-stroke preview.

## Missing

- wgpu: no tilt (the input wire has none), no preset previews. Coalesced events were not examined there.
- The tool-options preset list has no pictures; previews exist only in the React strip.
- No import of a bitmap tip from a picture. No name field for a saved preset (automatic name; the action accepts one).
- Next/previous preset keys (`🔭️view/🖊️brush-presets`) stay unmounted.
- No Python oracle, feature scenario or committed mutation quintet for a stamped stroke. The law added is Rust only.
- A stamped stroke holds at most 16 384 points (about 2 minutes at 120 Hz) and is refused beyond; it is not split into parts.
- The guest preview repaints a whole stamped stroke on every stream tick (no seeding), so its cost grows with stroke length. The host preview is incremental.
- Keyboard strokes with a stamped brush are previewed plain by the host until the commit arrives.
- The pixel-compute demand for stamps is an upper bound computed from the path; grant acceptance is untested.
- Behaviour change: pressure changes size by default, so a pen stroke is now stamped.

## Cost at size 200

One stamp visits 203 × 203 = 41 k pixels for a round tip (303 × 303 = 92 k square or bitmap). Default spacing is 50 px, so a pointer moving 50 px a frame adds one stamp per symmetry copy. The cost depends on the brush and the pointer travel, not on the 12 MP image.

Measured with the TS live preview on a 4000 × 3000 layer, 50 px per move, while the release build was running (noisy):

| Brush | Stamps a move | Median | p95 |
|---|---|---|---|
| round, default | 1 | 1.2 ms | 1.5 ms |
| spacing 5 %, flow 20 % | 5 | 5.5 ms | 7.8 ms |
| chalk, spacing 15 % | 1–2 | 7.0 ms | 20.6 ms |
| radial 8 | 8 | 13.2 ms | 20.5 ms |

So the 16 ms frame holds for ordinary brushes and is **exceeded at p95 by radial 8 and the chalk tip**; radial 32 would be about four times radial 8. `putImageData` and compositing are not included. Rust was not timed. The commit sweep is per row over all stamps of that row, so a long horizontal stamped stroke costs more than its stamps × 41 k; it is off the frame path.

## Shared files

With `features-style` (both dry-run clean): config `🦀️.rs` and its four schema files, `🖥️app/🦀️.rs`, `🗣️terminology`, wire laws, binary `borrowed.rs` and its test, text codec and grammar, fault notices, mutation `🦀️.rs`, `.proto`, `.graphql`, `.ts`, stroke-history test, `stroke-performance.rs`, `🖥️raster-host/🦀️.rs`.

`features-d` and `features-eyedropper` touch the same paint-tool options, tool-option fixture, terminology (and eyedropper also scene, raster host and Paint2dHost). Stacking with them was **not** tried.

Framework files (29 of 79): `pixels` (brush-tip, editing, materialize value), surface paint (model, gesture, live stroke, host, pixel tools), the `paint2d` scene, `Paint2dHost`, wgpu `paint2d`.

## Ran

`node` 24 with a `bun:test` shim (no `bun` here): brush-tip 6/6 (librsvg and Node base64 oracles), presets 2/2, preset strip 1/1, live stroke 20/20 (`sharp`), resend 5/5, paint tools 26/26. The config unit test did not load (`ajv` unresolved in the shadow). `rustfmt` parses all 44 changed `.rs` files. The fixtures' expected pixels of new cases were generated by the TS kernel, so only the oracle tests are independent of it.

## Run after the release build

```sh
C="repo cargo --store=shared --configuration=prototype --"
RA="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml"; FW=🧰️framework/Cargo.toml
$C check --manifest-path Cargo.toml -p semio-framework-pixels -p semio-framework-surface-paint --tests
$C check --manifest-path "$RA" -p semio-s-artifact-raster-raster-editor -p semio-s-artifact-raster-raster-host -p semio-s-artifact-raster-raster-io --tests
$C test --manifest-path $FW -p semio-framework-pixels-tests --lib
$C test --manifest-path Cargo.toml -p semio-framework-pixels --lib brush_tip
$C test --manifest-path Cargo.toml -p semio-framework-surface-paint --lib
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-mutations-pixels-tests --lib paint_stroke
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-stroke-history-tests --lib
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-command-tests --lib
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-editor-wire-tests --lib
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-editor-tests --lib
```

Also check the renderer crate that mounts `EngineCanvas` (it uses `semio_renderer_wgpu_scene_state`), the scene crate, and the TS tests above under `bun` plus the config unit test. A filter that matches nothing shows "0 tests".

Then in a browser: mouse stroke unchanged; pen pressure and tilt; each tip; symmetry; stabiliser ends where the pen lifts; wet stroke equals the committed pixels; undo; preset strip and save/delete.
