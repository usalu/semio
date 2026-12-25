# Terrain kernels: measurements and the grid cap

## Measurements

Harness: `📏️bench/🐍️.py` compiles the real kernel sources against small stubs with `rustc -C opt-level=3`. `--ref HEAD` measures the committed (before) code, no `--ref` the working tree (after). It is a prototype micro-benchmark: no job runtime, no mesh publication, no renderer. The machine was loaded (load average 18–26), so each number is the minimum of 7 alternating runs of the per-run median.

Grid 65×65, microseconds:

| Kernel | Before | After |
|---|---|---|
| Raise stroke, radius 4, 40 stamps | 201.5 | 8.3 |
| Smooth stroke, radius 4, 40 stamps | 214.3 | 28.0 |
| Smooth stroke, radius 64 (whole grid), 63 stamps | 2420 | 2591 |
| Single stamp, radius 4 | 6.2 | 1.4 |
| Contours 200 m, 17 routes | 1044 | 472 |
| Contours 50 m (refused: too dense) | 3094 | 1404 |
| Grade, 4 vertices | 23.1 | 6.8 |
| Grade, 512 vertices | 1488 | 116 |
| Pick, mean per ray (300 rays, 242 hit) | 51.1 | 1.06 |

A brush covering the whole grid gains nothing: its footprint is the grid.

Grid 257×257, projected by raising the constants in the harness only (single run), microseconds:

| Kernel | Before | After |
|---|---|---|
| Raise stroke r4 | 6039 | 41 |
| Smooth stroke r4 | 6333 | 89 |
| Smooth stroke r64 | 18280 | 17748 |
| Grade 512 vertices | 82455 | 4887 |
| Pick | 1813 | 10.4 |
| Contours 50 m and 200 m | refused (too dense) | refused (too dense) |

`golden` mode printed the outputs of the old and new kernels for edit, grade, contour and pick cases: the four files were byte-identical.

## Raising 65×65 to 257×257

Not implemented: the store and sync ceilings and the scene transport are outside the terrain files.

257×257 = 66 049 samples, 131 072 faces, mask 8 257 bytes (16 514 hex characters).

Paths: `A` = `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any`, `T` = `🧰️framework/🔨️modules/🗺️surface/🏔️terrain`.

### Outside the terrain files (decide first)

| Limit | Where | At 257×257 |
|---|---|---|
| 1 MiB retained bytes per store item | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/🦀️.rs:15` | A grid edit keeps the new and the prior grid. Two 66 049-sample grids are about 1 MiB as JSON text at 7–8 bytes per sample. Not measured in the store's own encoding. |
| Sync message 256 KiB, batch 1 MiB | `🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🦀️.rs:148,150` | `replace-elevation-source` carries the whole grid. It is not `sync_bounded`, so nothing refuses it early; a shared document needs a sample-patch mutation or a content-addressed grid. |
| Scene carries the grid as one JSON string | `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🌍️world3d/🦀️.rs:118` | About 0.5 MB re-sent and re-parsed per edit. Needs a binary or delta lane. |

### Inside the terrain files

| Limit | Where | Change needed |
|---|---|---|
| `ELEVATION_MAX_SIDE = 65` | `A/🧬️schema/📸️snapshot/🦀️.rs:55`, `A/🧬️schema/🗺️imported-map/🏔️elevation/🟦️.ts:4` | Raise both. |
| Row schema lists every width 2–65 (`oneOf`), mask `maxLength` 1058 | `A/🧬️schema/🗺️imported-map/🏔️elevation/🔣️.json:28,35,41-104` | Replace the `oneOf` with a semantic rule; mask 16 514. |
| Create-grid columns and rows | `A/✏️editor/🎮️commands/🏔️elevation-source/➕️create-grid/🔣️.json:12-13` | 257. |
| Mask arrays and `<= 65 * 65` | `T/🕳️missing-samples/🦀️.rs:4,31` | Derive from one side constant; 8 KiB arrays on the stack. |
| Grid and topology bounds, `used [bool; 65*65]` | `T/🦀️.rs:231,314`, `T/🔺️grid-topology/🦀️.rs:34` | One shared constant; heap the used set. |
| Scene projection rank tables: `u128` row bits and `u16` ends | `A/🧬️schema/💡️inferences/📤️media-export/📐️scene/🦀️.rs:8-64` | Hard break: rows wider than 128 and more than 65 535 vertices do not fit. Needs multi-word rows and `u32`. |
| ASCII grid file 64 KiB | `A/✏️editor/🎮️commands/📥️import-elevation/🦀️.rs:7` | Up to 13 bytes per cell, about 860 KiB worst case; wire cap is twice that plus 4 KiB (`A/✏️editor/🎮️commands/📂️local-file/🦀️.rs:12`). |
| Media `elevation:in` 64 KiB | `A/✏️editor/🦀️.rs:66` | Same size class. |
| Pick schema sample maximum | `T/🎯️pick/🧬️schema/🔣️.json` | 256 (now 64). |
| Brush stroke is one retained step, budget 7 500 µs | `A/✏️editor/🦀️.rs:228-232`, `A/✏️editor/🎮️commands/📐️edit-elevation/🦀️.rs` (`StrokeWork`) | A large smooth brush takes 18 ms at 257: yield between stamps. `MAX_STROKE_WORK` grows to about 42 million units. |
| 4 096 contour segments, 512 routes | `A/✏️editor/🎮️commands/📉️contours/🦀️.rs:20-22` | The hilly test surface is refused at 50 m and 200 m. Raise together with the 12–24 KiB overlay document budget, or simplify lines. |
| Mesh buffers as JSON from WASM | `T/🦀️.rs` (`terrain_tile_mesh_json`) and `🗺️WorldTerrainLayer/🟦️.tsx:70-77` | 66 049 vertices: use typed arrays. Three picks 32-bit indices by itself. |

Brush radius stays capped at 32 samples (`…/🎚️config/🧬️schema/brush.json:9`); decide whether that should scale.
