# 🔍️ Review of features B (first review) and features D, 2026-12-27

No cargo, bun or browser run; live source not edited. `gaussian`, `decontaminate`, `cube`, the selection refinement and the brush tip were compiled alone with `rustc` outside the workspace (stubs for `editing` and `RasterImage`); everything else is read, parsed (`rustfmt`, JSON, TypeScript type stripping) and unit-checked under `node`. Line numbers are those of the candidate tree `~/raster-integrated/new`.

`P` = `🧰️framework/🔨️modules/🔲️pixels`, `S` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `S/✏️editor`.

## Open: a real LUT cannot be stored

`S/🧬️schema/🖼️asset-content-and-patch/🦀️.rs:266`: the store holds at most 4096 bytes in one text field (bounds census, snapshot clone). features-b keeps the whole `.cube` text in a layer or filter parameter, so any table above about 5×5×5 would be refused by the store after the config or command had accepted it; 17³, 33³ and 65³ never work. Now refused up front with `raster.import.cube` (en, de) on every route. **Fix needed:** file the table as a content-addressed asset (a `size × size²` image) and keep its key in the parameter. That touches the model, the asset release rules, the compositor preparation and the filter draft, and needs a compiler.

## features-b: fixed in `features-b-2026-12-27.r2.patch`

| Where | Failing scenario | Fix |
|---|---|---|
| `P/🌫️gaussian/🦀️.rs:114` | A turn finishes whole rows or 64×64 tiles: at σ 100 one 1024-pixel turn does a 16k-pixel row (about 20M multiplications). | Exactly the budget per turn (a row span at a time). |
| same | 17 B/px asked, 68 MB at 4 MP (full 8 B/px intermediate plane). | Ring of `min(height, 2r+1)` rows; capacity computed by the job (`capacity_bytes`). About 9 B/px plus the ring. |
| `P/🌫️gaussian/🦀️.rs:219` and twin | Partly selected pixel over transparency: straight channels are mixed, so a red blur over `(0,255,0,0)` turns muddy. | Selection mix weighted by alpha; new fixture case. |
| `P/🧼️decontaminate/🦀️.rs:54` | A turn does whole rows (16k pixels). | Exact pixel budget. |
| `host/…/🔲️pixel-compute/🦀️.rs:202` | Fixed `17 × pixels` quote. | The job's own byte count. |
| `P/🎛️adjust/🧊️cube/🦀️.rs:25` and twin | A Windows `.cube` with a BOM is refused by Rust and accepted by TypeScript; `LUT_3D_INPUT_RANGE 0 1` (Resolve) refused; a second `LUT_3D_SIZE` accepted. | Both twins agree; fixtures extended. |
| `S/🧬️schema/🎛️adjustment-params/🦀️.rs:169` | A table above the store bound is accepted by config and fails later with a store fault. | Same 4096-byte bound in the parser, its TS twin and both JSON schemas. |
| `E/📌️panels/🛍️catalogue/🦀️.rs:39` | Exposure, vibrance and colour lookup layers are missing from the catalogue. | Three rows, en and de. |
| `E/📌️panels/🔍️inspection/🎛️parameters/🦀️.rs:143` | The LUT control is a one-line text field, which drops the line breaks a `.cube` needs. | **Load .cube file…** button: new `importCube` (picker) and `importCubeFile` (draft: config; layers: `patchLayers`). Mounted in `editor-commands-paint`. |

## Across the stack: fixed in `stack-fixups-2026-12-27.patch`

| Where | Failing scenario | Fix |
|---|---|---|
| `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🎨️paint2d-scene/🦀️.rs:159` (+ TS type, JSON schema) | **Choosing any of the six new filters** is rejected by the paint scene ("invalid paint filter options"). | The six names added. |
| fault-notice fixture | The classification test fails on `raster-wand-contiguous` (C), `raster-wand-sample-all`, `raster-selection-composite-missing` (D), and three eyedropper ids. | Classified. |
| wire-law counts | Several patches edit the same four numbers. | Set once here: 67 retained, 100 proofs and commands. |

## features-d: fixed in `features-d-2026-12-27.r2.patch`

- **Compositor inside a command step:** read against the export job, which drives `RasterCompositeWork` the same way (`with_original_effect`, `take_result`, `cancel`, `close_step`). Cancel and close reach the compositor, canvas and sample buffer. No defect found; only a compile and the close-after-every-turn test can settle it.
- **Limits** (`E/🧵️retained-commands/🦀️.rs:49`, `E/🎮️commands/🎯️select-pixels/🦀️.rs:27`): 1024 units a step means about 4,000 steps per composited layer and 4,000 more to resample at 4 MP. The contract now states `RASTER_PIXEL_TURN_WORK_UNITS` (65,536, as layer bake); older passes keep 1024; resampling takes 8192 (32 KiB copy grant). Capacity is demanded per phase (`4 × pixels` sample, compositor's own quotes), decoded items and output bytes are unchanged. `execution.json` and the app proof follow.
- The composite canvas (4 B per canvas pixel) stays allocated until the command closes. Not changed.

## Coloured mask undo: `mask-inverse.patch`

`S/🧬️schema/🔺️diff/🖌️repaint-canvas/🦀️.rs:20`. A content-keyed mask with colour was "restorable by region"; every repaint turns the whole mask into white plus coverage, so the cold inverse of paint, fill, magic erase and gradient restored the canonical form. Such a mask now takes the whole-image route. The retained publication path (what the app commits) already stored the raw old samples and was exact. Laws: `🧽️erase-similar/🧪️tests` (cold inverse: paint, fill, erase) and `host/…/🧪️tests/undo-regions.rs` (publication: fill, erase).

## Checked, no defect found by reading

- Gaussian weights and integer bounds; unsharp threshold (applies at `difference ≥ threshold`, alpha kept).
- Exposure acts on linear light (2.2); neutral exposure and vibrance are the identity for all 256 values. Vibrance formula and overflow.
- The table is applied by **tetrahedral**, not trilinear, interpolation (documented, exact in integers).
- Decontaminate is alpha weighted and keeps alpha. Smooth and contrast refinement.
- Adjustment kinds are stored as strings and parameters as a value map, so no codec enumerates them. The `Effect` hash in materialize covers tags 8–10. Filter inverse uses the repaint inverse.
- Cancel: the new jobs are dropped by `close_step`.

## Not fixed

- Decontaminate without a selection silently changes nothing.
- Layer-style and brush-tip kernels are unreachable in the app (features-style replaces the former).
- `editor-commands-2` is at exactly 32 of 32 source files again (34 with features-b r1 plus the LUT command). No new crate was made: that needs hand edits to every lockfile. The next file there forces a split.
- Line-level compile errors can only be excluded by the build; none found.
