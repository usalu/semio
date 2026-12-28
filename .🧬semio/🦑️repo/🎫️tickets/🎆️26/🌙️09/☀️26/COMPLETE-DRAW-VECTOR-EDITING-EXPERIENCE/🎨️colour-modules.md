# 🎨️ Colour modules (agent `colour`, 2026-12-22)

## Failures, gaps, unverified

- **Rust is written but not compiled, tested or parse-checked.** rustc and Cargo were off limits, and no toolchain here has `rustfmt`. It was only re-read by hand.
- **The TypeScript tests ran under Node with a local `bun:test` shim, not under Bun.** This is a hand check, not a passed test run. `repo test-file` was not run.
- **Nothing is mounted.** No user can reach any of this until the edits below are made and a picker or command calls them.
- **Toolchain side effect, undone.** `RUSTUP_TOOLCHAIN=stable rustfmt` made rustup download and install `stable-aarch64-apple-darwin` (451 MB, 23:27:55). I uninstalled it right away. `rustup toolchain list` shows only the two nightlies again. rustup may have refreshed its stable channel metadata.
- The 32-file limit of `semio-ui-contract` is avoided by an own crate, see the edit plan. Its manifest is written, not registered, not compiled.
- Vision: the matrices were read from the authors' page. The page does not say they apply to linear RGB; this code applies them to linear sRGB. Severity below 1 is a linear blend with identity, not the paper's intermediate tables.
- CMYK is the naive device formula, not colour managed.
- The lightness fix keeps the OKLCH hue, and keeps chroma only as far as sRGB holds it at that lightness. This reduction differs from the per-channel clip used everywhere else.
- Monochromatic sets have no library oracle. Expected values come from the stated rule (lightness + k/5, wrapping at 1) through color-convert.
- Swatch groups have no library oracle. The fixture is written by hand from the rules.
- Live cross-check tolerances against `@asamuzakjp/css-color` are loose for Lab (1e-3) and OKLCH (1e-2): differences of about 2e-4 (Lab) and 1.2e-3 degrees of hue (near-grey OKLCH) occurred. I did not find the cause.
- colord's Lab uses a rounded D50 white (96.422 / 82.521), so its tolerance is 0.05. `css-color` rounds `rgb()`, `hsl()` and `hwb()` results to 8 bits, so those fixture rows come from color-convert or by hand.

## Files (all new)

`C` = `/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🧬️contract/🎨️colour`
- `C/🦀️.rs`: mounts the four modules.
- `C/🌈️spaces`, `C/🎡️harmony`, `C/♿️contrast`, `C/👁️vision`: each has `🦀️.rs`, `🟦️.ts`, `🧪️tests/🧫️fixtures/🔣️.json`, `🧪️tests/🔬️unit/{🦀️.rs,🟦️.ts}`.

`W` = `/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎨️fill/📚️swatch-groups`
- the same five files.

## API

- spaces: `ColourModel` (rgb hsl hsb hwb cmyk lab oklch), channel table (`ColourModel::channels()` / `COLOUR_CHANNELS`), `from_rgb(model, rgb, previous)`, `to_rgb(model, values) -> {rgb, in_gamut}`, `parse_colour`, `format_colour(model, values, alpha)`, `linear_channel`, `encoded_channel`. Field values are UI units (rgb 0..255, percentages 0..100, OKLCH L 0..1). Hex output stays with the existing `ui_color_hex`; hex input reuses `parse_ui_color_hex`.
- Gamut rule: clip each channel to 0..1; `in_gamut` if no channel was off by more than 0.5/255.
- harmony: `harmony(kind, hue_model, rgb)`, base colour first.
- contrast: `relative_luminance`, `composite_colour`, `contrast_ratio`, `contrast_verdicts`, `nearest_lightness` (returns an 8-bit colour).
- vision: `vision_matrix`, `fe_color_matrix`, `simulate_colour`, `VisionJob::{new, advance, cancel, finish}` (limit 2^24 pixels).
- swatch groups (revised by the coordinator of the session after the main session's replay rule): swatches carry `global`; `apply_swatch_operation(groups, operation)`, `resolve_swatch`, `settle_paint(groups, paint)` for an event that carries paint, `settle_paints(groups, paints)` for the paints a swatch event changes. A linked paint takes the current colour of its global swatch; without one the link goes and the carried colour stays. Limits: 64 groups, 1024 swatches, ids of 64 characters, names of 256 bytes, 65 536 paints per call. The fixture section `concurrent` states seven cases, each applied in both event orders.

## Edit plan (phase B)

1. **Own crate `semio-ui-contract-colour`** (settles the 32-file limit of `semio-ui-contract`: that crate gets no new file). Nine source and test files, far below every limit. `C/🦀️.rs` is the crate root; the hex parser is called as `semio_ui_contract_components::parse_ui_color_hex`. The contract crate does not re-export it: the wgpu picker and draw depend on it directly, so `semio-ui-contract` and its many dependents do not rebuild.
   - `C/📦️packages/🦀️rust/{Cargo.toml,📋️project.json,📜️script.ts}` exist now (shape of `🧬️contract/🆔️identity`), not registered and not compiled.
   - Phase B: the main session adds the member and regenerates the lock with `repo dependencies lock` (list in `📦️new-crates-colour-export-view.md`). Each consumer gets a `path` dependency; no workspace-wide entry.
2. `…/🧬️schema/🎨️fill/🦀️.rs`, anchor:
   ```rust
   #[path="🖍️swatches/🦀️.rs"]
   pub mod swatches;
   ```
   replace with the same two lines followed by:
   ```rust
   #[path="📚️swatch-groups/🦀️.rs"]
   pub mod swatch_groups;
   ```
3. `🧰️framework/🔨️modules/🖱️ui/🧬️contract/package.json`, anchor `"./component": "./🧩️component/🟦️.ts",`; replace with that line followed by:
   ```json
   "./colour/contrast": "./🎨️colour/♿️contrast/🟦️.ts",
   "./colour/harmony": "./🎨️colour/🎡️harmony/🟦️.ts",
   "./colour/spaces": "./🎨️colour/🌈️spaces/🟦️.ts",
   "./colour/vision": "./🎨️colour/👁️vision/🟦️.ts",
   ```

Verified by reading: the anchors' text; `parse_ui_color_hex` is public in the components crate. Assumed: the draw schema crate has `serde_json` for tests (its neighbour `swatch-extraction` uses it).

Integration note: draw layers have no swatch reference field yet. `LinkedPaint` rows come from the schema batches 3 and 4 (`🎨️colour-persistence-design.md`).

## Checks actually run

- Each of the 5 `🟦️.ts` tests with `node --import <scratch>/colour/shim/hook.mjs <test>` (Node 24.22.3, shim for `bun:test`): spaces 5/5, harmony 2/2, contrast 4/4, vision 3/3, swatch groups 3/3. After the revision of swatch groups its test was run again the same way; see the session report for that result.
- `tsc --noEmit --strict` on the 5 modules (not the test files): exit 0.
- Fixtures were generated by `<scratch>/colour/gen.mjs` from color-convert, colord, `@asamuzakjp/css-color` and the published matrices, never from these modules. A few rows (hex, `rgb()` percentages, printed text, kept fields, grey cases) are hand-written expectations.
- Longest absolute path: 234 characters.

`<scratch>` = `/private/tmp/claude-501/s/648553828642/scratchpad`

## Test files for the coordinator

- `C/🌈️spaces/🧪️tests/🔬️unit/🟦️.ts`
- `C/🎡️harmony/🧪️tests/🔬️unit/🟦️.ts`
- `C/♿️contrast/🧪️tests/🔬️unit/🟦️.ts`
- `C/👁️vision/🧪️tests/🔬️unit/🟦️.ts`
- `W/🧪️tests/🔬️unit/🟦️.ts`
