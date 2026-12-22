# Selection refinement: grow, shrink, feather, colour range (2026-12-22)

`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`. Nothing Rust was compiled or run.

## Confirmed in source

`selectPixels` had only rectangle, ellipse, lasso, wand, all, invert and none. The four operations did not exist.

## Coordinator: lines needed in `X/✏️editor/🔌️app-assembly/🦀️.rs`

Without them `setSelectionRadius` is a retained route with no declared command, the radius slider and panel input do
nothing, and `wire-and-action-bridge-laws` fails.

Next to the `setFillTolerance` `.command(...)` line:

```rust
            .command(raster_internal_command("setSelectionRadius", LocalizedLabel::native("Set Selection Radius", "Auswahlradius festlegen"), "selection", ActionKind::View))
```

Next to the `setFillTolerance` `.action_describe(...)` line:

```rust
            .action_describe("setSelectionRadius", LocalizedLabel::native("Sets how far grow, shrink and feather reach from the selection edge, for this session.", "Legt fest, wie weit Erweitern, Verkleinern und weiche Kante von der Auswahlkante reichen, für diese Sitzung."))
```

Next to the `setFillTolerance` `.action_interactive_job(...)` line:

```rust
            .action_interactive_job("setSelectionRadius", InteractiveJobClassification::Migrated)
```

## Behaviour

- `selectPixels` methods `grow`, `shrink`, `feather` refine the current selection of the layer and target; they refuse
  with `raster-selection-empty` without one and ignore `mode`.
- `colorRange` matches every pixel of the layer whose four channels lie within `fillTolerance` of the reference (the
  wand's predicate) and combines through replace, add, subtract or intersect. Empty path: foreground colour (mask value
  in the alpha channel while editing the mask). One point: the sampled pixel.
- Grow and shrink use a square of side `2r+1` (not a disk: this keeps the cost independent of the radius and equals
  libvips). Feather is three extended box passes per axis, Gaussian `sigma = r/2`. The canvas is extended by its edge
  pixels, so a selection touching the edge does not shrink or fade from it.
- Radius: `RasterConfig.selection_radius`, 1..256, default 4.
- Cost: constant work per pixel of the selection's bounding box plus margin; 2 bytes per window pixel. The command
  still restores and rescans the full canvas coverage buffer once, linearly, as every selection method does.
- Progress and cancel use the existing `selectPixels` job; refinement reports the stage `selection-refine`.

## Changed

- `X/🧬️schema/🎯️selection/`: `🦀️.rs` mounts `🪄️refinement/` (algorithms, Rust and TypeScript tests, fixture).
- `X/✏️editor/🎯️selection/🦀️.rs`: re-exports `refinement`.
- `X/✏️editor/🎮️commands/🎯️select-pixels/`: `🦀️.rs`, `🧬️schema/🔣️.json`.
- `X/✏️editor/🎮️commands/🪄️set-selection-radius/` (new), `X/✏️editor/🎮️commands/🦀️.rs`.
- `X/✏️editor/🎚️config/`: `selection_radius` and `SetSelectionRadius` in Rust, preparation, initialization, the schema
  leaves and tests.
- `X/✏️editor/`: `🔁️action-bridge` (also lets `setFillTolerance` accept the string a number input commits),
  `🧵️retained-commands`, `🖥️app`, `🗣️terminology` (EN and DE labels).
- `X/✏️editor/📌️panels/🔍️inspection/`: four buttons and the radius and tolerance inputs; fixtures (operation rows 17 to 23).
- `X/✏️editor/🎭️modes/✏️edit/`: `🛠️tools/🎯️selection/` (new) radius slider for marquee, ellipse, lasso and wand;
  `tool-options.json`. `📌️panels/🦀️.rs` and the modes package root import `selection`.
- `✏️s/🔌️plugins/🖨️raster/🧪️tests/🧫️fixtures/🔏️publication-authority/🔣️.json`: the new config route.
- `X/✏️editor/🧪️tests/🔬️unit/🔁️wire-and-action-bridge-laws/🦀️.rs`: new command; also added the missing
  `SetSelectionMerge` and `RecenterComposite` rows (the keyword match was not exhaustive) and updated the stale counts
  to 27 routes, 37 proofs, 38 rows. The counts are derived from reading, not from a run.

## Checked

- `bun test` of `🪄️refinement/🧪️tests/🟦️.ts` and the config `🟦️.ts`: 31 pass, 0 fail.
- Grow and shrink equal `sharp` 0.34.5 (vips 8.17.3) exactly, tolerance 0. libvips morphology is binary with dark as
  foreground (`erode` is the maximum), so each coverage level is thresholded and compared.
- Feather is within 6 levels of 255 of `sharp.blur` (float, `minAmplitude` 0.001). Observed maximum 5: three box passes
  only approximate a Gaussian, and libvips truncates its kernel and rounds to 8 bits per axis.
- `selection-refinement-fixture.ts` regenerates the fixture. `selection-refinement-fuzz.ts` is a hand transliteration of
  the Rust state machine compared with brute force in 6000 random cases; it is not the Rust code itself.

## Untested

- Compilation and every Rust test.
- `publication-authority.json` already lacked `setSelectionMerge` and `recenterComposite`; left as is.
- The live UI.

## Size limits

`editor-commands` is now about 251.8 KB of 262,144 (27 of 32 files). The `raster-editor` crate (`✏️editor/🦀️.rs`)
measures about 267 KB by walking its mounted non-test sources, above the limit. My additions to it are below 0.5 KB;
check it before admission.
