# 🎨️ Raster features B, 2026-12-27

**State: one patch, Rust uncompiled, live source not edited.** No cargo run. All changed `.rs` files parse with `rustfmt`, all JSON parses, the patch applies with `-F0` on top of `port-rust` + `features-a` + `features-c`. TS twins ran under `node` 24 with a `bun:test` shim (no `bun` on PATH).

- Patch: `features-b-2026-12-27.patch` (71 files). Shadow: `~/raster-features-b/{base,new}` (base = live with the three earlier patches).
- No `Cargo.toml` or lock change: new kernels are mounted by `#[path]` in the existing `pixels` and `pixels-adjust` crates.

## Landing

```sh
cd /Users/ueli/Documents/semio && T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END" && for p in port-rust-2026-12-27.r2 features-a-2026-12-27 features-c-2026-12-27 features-b-2026-12-27; do patch -p1 --no-backup-if-mismatch < "$T/$p.patch" || break; done
```

`port-rust-core` + `port-rust-d2` in place of `r2` also applies.

## Overlap

| With | Files | How handled |
|---|---|---|
| port-rust | `apply-filter` command, `set-filter-parameter` | based on its result |
| features-a | `apply-filter` mutation (unknown-filter refusal), inspection operations, `select-pixels` schema, layer-tree helpers, terminology, app assembly, config schema | three-way merged; unknown filters stay refused |
| features-c | `pixel-compute`, app assembly, mutations `🟦️.ts` | based on its result, so **land features-c first** |

`P` = `🧰️framework/🔨️modules/🔲️pixels`, `S` = `✏️s/🔌️plugins/🖨️raster/…/✳️any`, `E` = `S/✏️editor`.

## Audit corrections

- **C7 is wrong: layer styles are not in the app at all.** `change-layer-style`, its command and inspector panel are unmounted files; no raster crate depends on `pixels-layer-style`. The same holds for brush presets (no mount of `🖊️presets` found) and for pen pressure (`P/🖊️pressure` is mounted in no Rust crate). They belong to the second wave that never landed (`second-wave-mount-live.patch`).
- C7 "no stroke effect": the style's `outline` (outside, centre, inside) already is the stroke. No second one was added.
- L1, L3, B11, B13, K7, K8, K9 confirmed missing.

## 5. Gaussian blur and unsharp mask: wired

- Files: `P/🌫️gaussian/` (new), `apply-filter` mutation (`gaussianBlur`, `unsharpMask`), `pixel-compute` (stepped, cancellable phases), config, draft preview (radius scaled on the reduced proxy), inspection rows, terminology, schemas.
- Exact integer FIR, `r = ceil(3σ)`, σ ≤ 100. Horizontal pass a row a step, vertical pass a 64 × 64 tile a step.
- Tests: `P/🌫️gaussian/🧪️tests` (fixture, any grant; libvips oracle within 2 levels). TS 2/2.

## 13. Exposure, vibrance, LUT: wired, LUT not usable by hand yet

- Files: `P/🎛️adjust/` (`Effect::{Exposure,Vibrance,Lut}`, new `🧊️cube/`, schemas), `materialize/value`, `adjustment-params` (3 new kinds, also as filters), kernel-job TS, controls, parameter panel, names and schemas.
- Tests: `🧊️cube/🧪️tests` (libvips gain and matrix, three.js `.cube` loader) 4/4; adjustment-params fixture has the three new kinds (14 pass, 1 fails only because the schema validator was stubbed).
- **Unfinished:** no `.cube` file import. The panel field is a single-line text input, which drops the line breaks a `.cube` needs, so today a LUT can only be set through the action. It needs a file-pick command. The table is stored as the whole text in the layer parameter (a 33³ cube is about 1 MB): move it to the asset pool before relying on it over sync.

## 14. Layer effects: kernel done, not reachable in the app

- Files: `P/💄️layer-style/` and `🖼️render/` (inner shadow, outer and inner glow, colour and gradient overlay; model, edit fields, validation, renderer, TS twin, schemas), the unmounted inspector panel and its labels (en, de).
- Tests: style edits 15/15, render 19/19 against librsvg including 5 new cases.
- **Unfinished:** mounting layer styles in the raster plugin (model field, diff, codecs, command, panel, compositor). Nothing here makes an effect visible in the editor.

## 15. Refine edge: wired

- Smooth and contrast: `S/🧬️schema/🎯️selection/🪄️refinement` (methods of `selectPixels`, rows beside grow and feather; strength is the selection radius). Tests 15/15 (libvips box mean and line).
- Decontaminate: `P/🧼️decontaminate/` (new), a filter with radius 1–16 that needs a selection. Tests 2/2.
- **Unfinished:** no smart-radius edge detection and no output-mode choice (result is the selection; "Mask from selection" already exists). Decontaminate has no preview on images above the proxy bound.

## 8 and 16. Pressure, tilt, tips, spacing, flow, stabiliser, symmetry: kernel only

- `P/🖌️brush-tip/` (new, Rust and TS): round, square and diamond tips with roundness and angle, spacing, flow, pressure on size or flow, tilt flattening, stabiliser, replication through any symmetry copy function (`pixels-symmetry::copies` fits). Tests 3/3 (librsvg ellipse, closed-form flow).
- **Unfinished: nothing in the app uses it.** Needs: tip, pressures and tilts on `PaintStroke` (binary, text, proto, graphql, JSON, TS), the stroke kernel route (retained and chunked), tool options, and pointer pressure and tilt in the React and wgpu gesture hosts. Do it as one change on top of the second-wave pressure work.

## Cost per pixel

| Kernel | Operations | 4 MP |
|---|---|---|
| Gaussian | `8(r+1)` mul, `16r` add, 3 div | σ 2: 0.22 G mul; σ 10: 1.0 G; σ 100: 9.6 G |
| Unsharp | Gaussian + 3 mul, 9 add, 3 div | |
| Exposure | 3 table lookups | negligible |
| Vibrance | about 10 mul, 3 div | 40 M mul |
| LUT | 3 mul/div, 3 compares, 12 mul, 9 add, 3 div, then 6 mul, 3 div to mix | about 0.1 G |
| Smooth | two sliding box passes and 1 mul, 1 div, constant in radius | |
| Contrast | 1 mul, 1 div | |
| Decontaminate | 16 add; edge pixels + 9 mul, 6 div | |
| Brush stamp | 6 mul, 5 add, ≤1 sqrt per covering stamp; about `1/spacing` stamps | |

Live preview at 4 MP uses a proxy reduced by 3 (about 445 k pixels), so σ 30 costs σ 10 on the proxy: about 0.11 G mul. The existing full-size compose and asset step comes on top. Nothing was timed.

## Risks only a compile or run can settle

- All types and borrows.
- The neighbourhood phase advances whole rows or tiles, so one turn can exceed its work budget (up to one row or 4096 pixels); it asks for 17 bytes a pixel of capacity (68 MB at 4 MP). Check the retained grant accepts both.
- History replay of a filter leaf still runs to completion in one call, as existing filters do.

## Run after landing

Through `repo`: `pixels`, `pixels-adjust`, `pixels-layer-style` and `-render` tests; raster model, mutation, io, editor, host pixel-compute tests; the TS tests named above under `bun`, plus config unit and apply-filter effect tests, which could not resolve workspace packages here. `P/🎛️adjust/🧪️tests/🟦️.ts` fails 2 cases identically on unchanged live under the same shim. Then in a browser: Gaussian and unsharp with preview, apply, undo; an exposure and a vibrance layer; smooth, contrast and decontaminate on a feathered selection.
