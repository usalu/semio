# Worker C: exchange formats of the 2D map

## What works now (sources; package build not completed, see below)
- Import (binary, data URL, as the terrain editor): `.geojson/.json`, `.topojson` (also `.json` topologies, quantized), `.gpx`, `.kml`, `.kmz`, `.csv`, `.wkt` (MULTI*, GEOMETRYCOLLECTION, Z/M, SRID), `.zip` Shapefile (several layers, dbf attributes, cp1252/UTF-8 via .cpg) and bare `.shp`.
- Export added: KMZ, WKT, zipped Shapefile (points/lines/areas, WGS84 .prj, UTF-8).
- Coordinate systems (.prj, GeoJSON crs, WKT SRID): WGS84/ETRS89, EPSG:3857, UTM, LV95/LV03 (swisstopo approximate formulas, about 1 m). Anything else refused under its name.
- Limits per import: 8 MB file (was 256 KB), 5,000 features (was 1,000), 4 MB feature data, 240 KiB per feature; export 16 MB. Archives: 1,024 entries, 32 MB unpacked.
- Six new refusals in English and German.

## How it is reached
Command "Import Map File…", drag and drop of every extension above, "Export Map File" format picker.

## Fixed outside the lane
`🧰️framework/…/🏪️store/🎮️one-item/🦀️.rs`: live had `ARTIFACT_STORE_ONE_ITEM_MAXIMUM_WORK_ITEMS = HistoryReadLimits::MAXIMUM_FIELDS` (128), so any gesture above 64 features was refused (`mutation.too-large`). Restored to 65,536 (the HEAD and shipped value).

## Files (under the gismap `✳️any` folder unless noted)
- `🚪️io/🗺️exchange/`: `🦀️.rs`; new `📦️archive`, `🧭️crs`, `🔶️shape`, `🔷️wkt`, `🧩️shapefile`, `🕸️topology`; tests `🧪️tests/🔷️formats/{🦀️.rs,🟦️.test.ts}`, fixtures `🧪️tests/🧫️fixtures/🗂️formats/🔣️.json`
- `🚪️io/📥️import`: new `🔷️wkt`, `🧩️shp` (KMZ is read in `🪜️reading`), `🔣️json/…/🗺️topojson`, `🔣️json/…/🧭️referenced`; changed CSV reader
- `🚪️io/📤️export`: new `🔷️wkt`, `🗜️kmz`, `🧩️shp`
- `✏️editor`: transfer command, its tests and fixtures, manifest (own lines), play-app-editor (one line), gis2d `Cargo.toml` (base64), unit and import-reload tests (`ImportMapFileContent::of`)
- `👁️viewer/📦️packages/🦀️rust/Cargo.toml` (deflate)
- Fixture generator: `round-3/c-fixtures.py` (Python struct/zipfile/math). The ZIP container already existed (`semio_framework_deflate::zip_archive`).

## Tests, real results
- `rustc --test` over the pure modules (shape, wkt, crs, shapefile, topology): 6/6 passed, including every truncation and byte damage of the shapefile vectors.
- Vitest (fflate, d3-geo, d3-dsv, ajv, jsdom): 2 files, 9/9 passed.
- `rustc --emit=metadata` against lane rlibs with stubbed neighbours: all new readers/writers/archive and the transfer command (without its export job) type-check.

## Follow-up (sources only)
- Also changed: `🧰️framework/…/🗜️deflate/🎒️zip/🦀️.rs` (`data_range`), GeoJSON leaf (`GeoJsonMapImport`), shapefile codec (record-wise), `play-app-editor` import branch.
- Coordinate systems: `.prj`/URN recognition moved to `🧰️framework/…/🗺️surface/🧭️geodetic-projection/📜️definitions`; the map's `🧭️crs` only reads headers and converts through the shared maths. Definition fixtures moved into the shared `🔣️.json`.
- Import is a stepped job (`📥️import-job`): decode, unpack (128 KiB), scan (256 KiB), parse (48 KiB or 250 records), build (250 features), with progress text and cancel. New `🪜️reading`, `✂️spans`. Still one step each: parsing a TopoJSON or a single huge GeoJSON geometry. The store's publication is the framework's own.
- Reopen: cause 1, map code: `GisMapDiff::apply` rebuilt and hashed the whole list per created row; insert-only deltas now go in place (`🧬️schema/🔺️diff/🦀️.rs`). `round-3/c-replay-timing.rs` (stubs): 900 rows 156→72 ms, 2,152 943→724 ms, 5,000 6.98→4.21 s.
- Cause 2, framework, not changed: `🏪️store/🔁️replay/⏩️replay-owned-state-operations/🦀️.rs` calls `fold_operation` (clones the whole snapshot per operation). Proposed: `fold_operation_into(Arc::make_mut(state), …)` there; also skip `index_rows` in `🪡️list-delta/🦀️.rs::commit_onto` when `modified` is empty.

## Tests after the follow-up
`rustc --test`: formats and scans 7/7, shared projection 2/2. Vitest formats 3/3. Type-checked against build libraries with stubbed neighbours: reading pipeline, archive, leaves, transfer command. The job file, the diff and GeoJSON leaf changes and all in-crate tests are not compiled.

## Not verified
- No package build or browser run. The 5,000-feature and 8 MB limits are unmeasured in the product.
- Heights in Swiss systems are kept as given. Shapefile export keeps names to 10 and texts to 254 bytes.

## Second follow-up
- Imports fill `label` from label/name/title/bezeichnung/name:<language> (`🌍️geojson/🏷️caption`, fixture test 1/1); paste stays verbatim; map captions now prefer `label` over `name` (gis-policy and its fixture); GPX export names a feature by `label` when it has no `name`.
- Size limits on the way all admit 8 MB; only the retained job's output bound was tight (now twice the feature data bound).
