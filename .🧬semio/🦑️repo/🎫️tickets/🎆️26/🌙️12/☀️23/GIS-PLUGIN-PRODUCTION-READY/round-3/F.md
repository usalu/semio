# F: terrain editor, Rust side

**Not compiled.** No crate build or `cargo test` of my changes succeeded: the three lane runs that got past waiting failed in other crates. Proven only by standalone `rustc --test` (edition 2021) and bun.

## What it does (in the sources)

- Import Elevation File… (`importElevationGrid`, also drop): `.asc .xyz .hgt .tif .tiff .png`. Arguments: reference system, UTM zone, height of PNG black and white.
- GeoTIFF strips and tiles, int16/uint16/int32/float32, stored/LZW/Deflate/PackBits, predictor 1/2/3, both byte orders, scale+tiepoint or transformation, geo keys, GDAL nodata.
- Systems WGS84/ETRS89, Web Mercator, UTM, LV95, LV03 (`surface/🧭️geodetic-projection`, free for C to adopt). Projected grids are resampled into lon/lat, inside the rectangle of the four corners (thin edge wedges are cut).
- Export picker: PNG picture, PNG heightmap (16 bit), GeoTIFF (float32, WGS84), in English and German.
- Brushes: Draw Ramp (key `p`), Roughen Terrain (key `n`), with previews in Rust and TypeScript. `editElevation` takes `ramp`, `noise`, `seed`.
- Refusals: viewer faults in `👁️viewer/🚫️refusals` (the viewer may not import the editor), camera and unknown action in the editor table.

## Outside my folders

- `ShellHelpers/🎞️media-import/🟦️.ts`: added `gis/importElevationGridFile` and `gis/importTerrainFile` to `OWN_COMMAND_WIRE_ACTIONS`. Without it the shell refuses any gis file above 64 000 characters, so large ASCII grids never reached the program.
- `plugin/📜️declaration/📨️emission/🦀️.rs`: added `OriginalHostConfigurationMutation` to the `pub use` (the host crate imports it).
- Inferences `Cargo.toml`: added `semio-framework-deflate` and `semio-framework-pixels`.
- `surface/🏔️terrain`: mounts `geodetic_projection`; brush preview extended.

## Tests with real results

- Harness over the real sources with stubbed crate boundaries: 41 passed (18 format vectors written by Python `struct`/`zlib`/own LZW and PackBits, 17 refusals, truncated and bit-flipped input without panic, SRTM, projections against Python Snyder series and swisstopo's example, old ASCII grid fixtures).
- Ramp/noise inference and Rust preview against Python vectors: passed.
- bun: brush tests 5 pass, local-file 3 pass, edit-elevation 3 pass. vitest: media-import 13 pass. Ajv: 8 new commands valid.
- GeoTIFF writer read back with Python `struct`: values and tags as expected.

## Not verified / open

- Compile of surface terrain, inferences, editor, viewer; all repo Rust tests, including the new exchange export test and the updated fixtures.
- Browser: argument form of the import, speed of a 26 MB tile (about 1 000 chunks of 32 KiB), memory.
- Still English only: 3 mutation outcome messages (the outcome API takes one string, commands validate first) and 2 `MediaError` payloads.

## Seen on the way

- Lane breaks from the lagging replica: missing `session_admission_wait` (blocker `g1-m07-924`), then `semio_s_artifact_stdio_gltf_draco` unresolved.
- I once stubbed that method in `~/.g/next` only; restored and checked identical to the backup and the live file.
