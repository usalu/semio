# Elevation grid limit: 129×129

Decision: 129 samples per axis (16 641 samples) fits without changing any store or sync ceiling. Rust is not compiled or tested yet; byte counts are computed from the encoder code, not measured.

## Worst case against each ceiling

Encoding (`🧰️framework/🔨️modules/🎒️pack/🌱️value/📝️record-encode/🦀️.rs`, `encode_seq`): an integer row is `tag + varint count + zigzag LEB128 per sample`, at most 5 bytes for an `i32`.

| Ceiling | Worst case at 129 | Limit |
|---|---|---|
| Sync operation, diff + inverse payload (`is_shareable_operation`) | row 3 + 129·5 = 648; rows 3 + 129·648 = 83 595; mask 4 162; framing < 150; op ≤ 87 910; both ≤ 175 820 B | 262 144 B |
| Sync batch / edit | ≤ 176 KB | 1 MiB / 64 MiB |
| Store one item retained bytes | `cold_mutation_apply_preparation_factory` declares `size_of::<M>()`, independent of the grid; two grids as `i32` are 133 KB | 1 MiB |
| SQLite rows | 3 + 16 641 | 1 000 000 |

Sync alone would admit side 157 at worst-case sample values (158 does not). 129 = 2⁷ + 1 was the requested target.

## Terrain-owned bounds (raised or changed)

| Bound | Worst case at 129 | New value |
|---|---|---|
| Side (`missing_samples::MAX_GRID_SIDE`, `ELEVATION_MAX_SIDE` in Rust and TS) | | 129 |
| Mask hex | 4 162 | derived; schema `maxLength` 4162 |
| ASCII Grid file | 129²·13 + 1 152 = 217 485 B | 256 KiB (was 64 KiB; wire cap unchanged) |
| Media `elevation:in` JSON | 129²·12 + 4 162 ≈ 204 KB | 256 KiB |
| Media `scene:out` JSON | 133 128 floats ·16 + 98 304 indices ·6 ≈ 2.7 MB | 4 MiB (segmented download ceiling 32 MiB) |
| Scene projection rank tables | 129 vertex and 256 face columns exceed `u128` | per-row `u16` ends only; columns asked from the topology. Leaf is smaller than before |
| Brush stroke, one retained step, 7 500 µs | 64 stamps over the whole grid would be 10.7 M units, about 10 ms | `MAX_STROKE_WORK` = 16 641 + 64·65²·10 + 1 (about 2.7 M): every configured brush radius (≤ 32) is admitted, larger direct strokes are refused with `ElevationStrokeLimit` |

The stroke does not yield between stamps: the work ceiling refuses instead. A resumable stroke would need a retained partial grid with controlled retirement.

The row schema now states `minItems`/`maxItems` per row and declares `x-semio-invariant` `equal-width-rows`; Ajv alone no longer refuses ragged rows, the Rust and TS parsers do.

Neutral fixture: `🧬️schema/🧪️tests/🧫️fixtures/📏️grid-limit/🔣️.json`, read by `📏️grid-limit/🟦️.test.ts` (Ajv and parser) and by the elevation-edit Rust tests.

## Open

- Compile and run the Rust tests, including the mounted maximum ASCII picker (now 8 chunks).
- Contours keep 4 096 segments / 512 routes: dense surfaces are refused more often at 129.
- The scene export now costs O(width) per written number.
- Generated descriptors still carry the old action description and have not been regenerated.
- 257 remains blocked: see `📓️performance.md`.
