# Colour adjustments and retouch brushes (2026-12-22)

`A` = `🧰️framework/🔨️modules/🔲️pixels/🎛️adjust`, `X` as in `implementer-brief.md`, `P` = `🧰️framework/🔨️modules/🔲️pixels`.

## What existed (read in source)

| Feature | Destructive filter (`apply-filter`, `PixelOperation`) | Adjustment layer |
|---|---|---|
| brightness, contrast | yes | yes (`brightnessContrast`, the only kind) |
| saturation, gamma, threshold, posterize, invert, grayscale, blur, sharpen | yes | no |
| levels, curves, hue, colour balance, noise, gradient, clone, smudge, dodge, burn | no | no |

The model to extend is `RasterLayerNode::Adjustment {adjustment_kind, params}` for layers and `ApplyFilter` for destructive edits. The crate uses the same kind names and parameter names, so no second model is introduced.

## Part 1: the crate

`semio-framework-pixels-adjust` in `A`: schema (`🧬️schema/` JSON, Rust, TypeScript, GraphQL, proto), Rust kernels, TypeScript twin `A/🟦️.ts`, fixture `A/🧪️tests/🧫️fixtures/🔣️.json`, Rust and TypeScript tests. Only dependency: `semio-framework-pixels-tiles` (`Rect`, `Progress`, limits). Dev dependencies: `serde_json`, `semio-framework-pixels`. It does not depend on `semio-framework-pixels`, so the compositor there can depend on it later.

- `EffectJob` (levels, curves, hue/saturation/lightness, colour balance, threshold, posterize, noise, linear and radial gradient with 2 to 16 stops and optional dithering): any window, bounded pixels per step, drop to cancel.
- `BrushJob` (clone, dodge, burn): coverage is the maximum over the stamps, computed from original pixels only, so windows and stamp order do not matter. A clone takes a second window, moved by the offset.
- `SmudgeStroke`: sequential, one stamp per step, each with the window it reads and writes.
- Alpha: point effects never change alpha; gradient stops interpolate premultiplied; clone and smudge blend premultiplied.

### Same bytes on every platform
- Everything is integer arithmetic on integer parameters (gamma in hundredths, stroke points in 1/16 pixel).
- Gamma: own fixed-point `log2` and `2^x` (`pow_q`), no platform `pow`.
- Square roots: IEEE `sqrt` only seeds an exact integer square root.
- Gradient source-over: the `f64` formula of `editing::source_over`, only `+ - * /` and `round`.
- Noise: a 32-bit integer hash of seed, x, y and channel.
- TypeScript intermediates stay below 2^53.
- Not proven: no Rust build or wasm32 run was made.

### Test run (TypeScript only)
`bun test ./P/🎛️adjust/🧪️tests/🟦️.ts`: 22 pass, 0 fail. `tsc --strict` on the twin and the test: no output.

| Check | Independent side | Bound |
|---|---|---|
| hue +120 | `sharp` recomb (channel permutation) | exact |
| threshold on greys | `sharp` threshold | exact |
| covering clone | `sharp` extract and composite | exact |
| first smudge step, covering brush | `sharp` extend (copy) and extract | exact |
| hard dab | SVG circle via `sharp`, fully inside and outside pixels | exact |
| posterize 2..256 | existing `PixelEditJob` | exact |
| threshold on colours | existing `PixelEditJob`, except exact luma ties | exact |
| levels without gamma, two-point curve | `sharp` linear | 1 |
| lightness, colour balance per tonal half | `sharp` linear | 1 |
| levels gamma, four-point curve, HSL | floating point formulas in the test | 1 |
| covering dodge and burn, range all | `sharp` composite of white or black | 1 |
| linear and radial gradient | librsvg via `sharp` | 2 |
| noise | BigInt hash (exact), `sharp` stats (mean and deviation within 0.5) | as stated |
| dithering | 8x8 block mean equals the ideal value | 0.05 |

Fixture outputs were produced by the TypeScript twin (`adjust-fixture-generator-2026-12-22.ts`); the independent checks above are what validate them. Windows of 1, 3, 5, 7, 8 and 64 pixels equal the whole image. Dodge and burn per tonal range have no third-party counterpart.

4000x4000 (1,024 tile windows, TypeScript, machine busy with a compile): levels and curves 92 to 170 ms, colour balance 105 to 245 ms, threshold 138 ms, posterize 104 ms, hue/saturation 0.7 to 2.1 s, noise 0.5 to 0.7 s, gradients 0.9 s. The Rust twin of this case is `#[ignore]`; run it in release with `--ignored --nocapture`.

### Not met
- Rust is written but never compiled or run.
- Threshold differs from the old float `PixelOperation::Threshold` where the integer luma equals the level exactly (the float sum can land just below). Part 2 removes the old line.
- Brushes are not timed.
- No gradient on a mask (alpha only) kernel.
- Parsing a `params` map into `Effect` is not in the crate.
- The TypeScript twin is not re-exported from `P/📦️packages/🟦️typescript`, and its test is not in `P/🧪️testing/🧭️ownership/🔣️.json`.

### Workspace
Added to `Cargo.toml`, `🧰️framework/Cargo.toml`, `📋️build-owners.json`. New `Cargo.lock` package `semio-framework-pixels-adjust` 0.1.0 with dependencies `semio-framework-pixels`, `semio-framework-pixels-tiles`, `serde_json`.

Coordinator: compile and test with `repo test-rust` for `semio-framework-pixels-adjust`.

## Part 2: plan (nothing below is done)

Order: 2.1, then 2.2 and 2.3 together, then 2.4, 2.5. The raster tree changed since the audit (for example `groupLayers`, `mergeLayers` exist), so re-read each file first.

### 2.1 Framework
1. `P/🧩️compositing/🗂️layers/🦀️.rs`: replace `RasterStackContent::BrightnessContrast` handling with an added `Effect(Effect)`; `P/🧩️compositing/🦀️.rs`: `CompositeContent::Effect`, `Command::Effect {kernel, style}`. The compositor works in `f64` straight colour: round to bytes, `Kernel::apply` with canvas x and y, mix by opacity and mask as `Command::Adjust` does. `🔲️tiles/🦀️.rs` `style_shape` and command equality need the new arm. Same in both `🟦️.ts` twins and the `🗂️layers` and `🔲️tiles` schemas. Add `semio-framework-pixels-adjust` to `P/📦️packages/🦀️rust/Cargo.toml`.
2. `P/🪄️materialize`: `Intent::Effect(Effect)` (one tile per unit), `Intent::Retouch {retouch, stroke, selection}`: dodge and burn per tile; clone reads the moved window from the input tiles; smudge runs one stamp per unit through the tiles `EditJob` on the partial result. Extend the intent id encoding and `🧬️schema/*`. Unsupported today, so both need fixtures comparing against whole-image results.
3. `P/✍️editing`: delete the float `Threshold` and `Posterize` arms and route them to `Kernel` (needs the same dependency). `PixelOperation` derives `RetireOwned`; keeping effects in `Intent` avoids adding that derive to the new crate.

### 2.2 Adjustment layers (non-destructive)
Kinds: `levels`, `curves`, `hueSaturation`, `colorBalance`, `threshold`, `posterize`, `noise`, next to `brightnessContrast`. One function `effect_from_params(kind, params) -> Result<Effect, field>` in `X/🧬️schema` is the only parser, used by mutation validation and compositing. Each kind has identity defaults.

| File under `X` | Edit |
|---|---|
| `🧬️schema/📐️layer-model`, `🧬️schema/🔣️.json` and the other leaves | closed list of kinds and their params |
| `🧬️schema/🌳️layer-tree-helpers/🦀️.rs` | `create_adjustment_layer(kind)` with defaults |
| `🧬️schema/🧬️mutations/🎛️change-layer-adjustment-parameter` | `parameter`, `expected`, `value` take any parameter value (number, string, list), not only `RasterAdjustmentNumber`; validate the resulting whole effect |
| `🧬️mutations/🎚️change-layer-adjustment-kind` | accept the new kinds, reset params to defaults, inverse restores old kind and params |
| `🚪️io/🧩️composite-and-media/🦀️.rs` (:52) and `🧵️prepare/🦀️.rs` | build `RasterStackContent::Effect` |
| `🚪️io/💾️binary/🧬️mutations`, `📝️text/🧬️mutations`, `🪶️sqlite`, snapshot records | list values in params; hand-write fixtures |

Replay and undo: parameter edits are swaps with `expected`; undo swaps back. Two users: different parameters of one layer both apply; the same parameter: the second is refused (`TargetMismatch`). Two edits that are valid alone but not together (input black above input white) must be refused by the whole-effect check in `diff`. Pixels are never rewritten.

### 2.3 Destructive filters
`ApplyFilter {layerId, filter, amount, selection}` becomes `{layerId, filter, params, selection}` with the same params as the layer kinds (`filter` = kind); fixtures rewritten by hand. Files: `🧬️mutations/🌈️apply-filter/{🦀️.rs,🔣️.json,🧬️schema}`, `✏️editor/🎮️commands/🌈️apply-filter`, `🌈️set-filter-kind`, `🎚️set-filter-amount` (becomes `setFilterParameter`), `✏️editor/🎚️config/🌈️filter-options`. Effects run `EffectJob` through `🖼️pixel-edit` with its existing progress and cancel; selection bytes are the job's coverage. Undo: the existing painted inverse (`set-layer-image` once tiles land). Two users: both filters apply in history order; with tiles the second becomes derived and settles. Noise: the seed is chosen once by the command and stored in the payload.

### 2.4 Gradient and retouch strokes
- New mutation `gradient-fill {layerId, gradient, selection}`, modelled on `🪣️fill-region`; command `paintGradient`; tool `paintGradient` (drag start to end; keyboard: move start and end with arrows, Shift for 10 px, Enter commits, Escape cancels).
- New mutation `retouch-stroke {layerId, retouch, stroke, selection}`, pixels only; command `retouchStroke`, modelled on `🖌️paint-stroke` including its bounded preview and abort path. Tools `retouchClone`, `retouchSmudge`, `retouchDodge`, `retouchBurn`. Pointer positions are rounded to 1/16 pixel once, by the author.
- Replay: both are pure functions of the base they land on. Undo: previous region. Two users: both strokes are kept in history order; a clone or smudge then reads the other user's pixels, the same on every replica.
- Clone source point and aligned offset are local ephemeral state (`👥️presence` or window config); only the resulting offset enters the mutation. Show the source cursor.
- Also: `✏️editor/🎮️commands/🦀️.rs` (enum), `🔁️action-bridge`, `🔌️app-assembly` (actions, descriptions, keybindings: check free keys, do not reuse `b e g i l m w`), `🎭️modes/✏️edit/🦀️.rs` (`RASTER_TOOLS`), `🛠️tools` (size, hardness, strength, range, shape, dither), `🖥️app` (pointer dispatch).

### 2.5 Panels, preview, keyboard, language
- `✏️editor/📌️panels/🔍️inspection/🦀️.rs` (:139): one section per adjustment kind. `🌈️operations/🦀️.rs`: the same sections for filters, with Apply and Cancel.
- Curves: a list of points (input, output number fields, add and remove buttons). A draggable curve needs a framework element; I did not look for one.
- Live preview: a local ephemeral draft `{layerId, effect}` in the composite window transient, rendered like the stroke preview (`🖥️app/🦀️.rs` around :519), visible tiles first, superseded drafts cancelled. Commit on blur or Enter writes one mutation; Escape drops the draft.
- Keyboard: every control reachable by Tab, arrows step 1, Shift steps 10, each control labelled.
- `🗣️terminology/🦀️.rs` pairs (EN / DE): Levels / Tonwertkorrektur; Curves / Gradationskurven; Hue/Saturation / Farbton/Sättigung; Lightness / Helligkeit; Colour balance / Farbbalance; Shadows / Tiefen; Midtones / Mitteltöne; Highlights / Lichter; Preserve luminosity / Luminanz erhalten; Threshold / Schwellenwert; Posterize / Tontrennung; Noise / Rauschen; Seed / Startwert; Monochrome / Monochrom; Gradient / Verlauf; Linear / Linear; Radial / Radial; Dither / Dithering; Clone stamp / Kopierstempel; Smudge / Wischfinger; Dodge / Abwedeln; Burn / Nachbelichten; Strength / Stärke; Input black / Tiefen (Eingabe); Input white / Lichter (Eingabe); Output black / Tiefen (Ausgabe); Output white / Lichter (Ausgabe).
