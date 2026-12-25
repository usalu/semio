# 📥📤 gismap IO audit (read-only)

Scope: every import/export format of the gismap artifact. Read-only: no source was modified, and no cargo, build, test or git-mutating command was run. Findings come from reading source only. Behaviour not executed is marked "unverified".

Shorthand used below:
- `G` = `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any`
- `IO` = `G/🚪️io`, `EDT` = `G/✏️editor`, `GEO` = `IO/📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/🌍️geojson/🦀️.rs`
- `STDIO-GEO` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/🏅️standards/🔖️rfc8259/🪆️subsets/🌍️geojson/🧬️schema/🦀️.rs`

## 1. Format matrix

| Format | Import | Export | Editor UI (gismap) | Round trip | Third-party check | Limits |
|---|---|---|---|---|---|---|
| GeoJSON RFC 7946 | `IO/…/geojson/🦀️.rs` (lossy, documented) | `IO/…/geojson/🦀️.rs` (semantic) | none | semantic, tested | `geojson` crate, dev-dep (`IO/🧪️tests/🔬️unit/🦀️.rs:132-182`) | none |
| Generic JSON | `IO/…/json/rfc8259/any/🦀️.rs:8-17` | `IO/…/json/rfc8259/any/🦀️.rs:10` | `export-media:map:out` JSON only | no test found | none | none |
| TXT (DSL carrier) | `IO/…/txt/🦀️.rs:12-14` | `IO/…/txt/🦀️.rs:9` (exact) | none | exact, tested (`io/🦀️.rs:211-229`) | Python oracle in hub `io-boundary/text-export.test.ts` | none |
| DXF R12 | `IO/…/dxf/r12/🦀️.rs:12-15` | `IO/…/dxf/r12/🦀️.rs:13-14` | none | world geometry only | none (own reader) | none |
| DWG | `IO/…/dwg/ac1018/🦀️.rs:12-15` | `IO/…/dwg/ac1018/🦀️.rs:13-14` | none | world geometry only | none (prefix `AC10` check only) | none |
| SVG 1.1 | none | `IO/…/svg/1.1/🦀️.rs:12-13` | none | picture, lossy | own parser (`<path` count) | none |
| PNG 1.2 | none | `IO/…/png/1.2/🦀️.rs:12-13` | none | picture, lossy | own decoder | none |
| PDF 1.4 | none | composed at hub root, not in `io_registry` | none | unverified | unverified | unverified |
| SQLite | `IO/🪶️sqlite` snapshot codec, not a file kind | none | none | sqlite tests exist | none | control limits (`sqlite/…/snapshot/🦀️.rs:23`, `cells/🦀️.rs:12`) |
| Binary (native pack) | `IO/🧬`/`IO/💾️binary`, `from_binary` (`IO/🦀️.rs:293-295`) | native | none | binary tests exist | none | unverified |
| Editor `map:out` | n/a | JSON via `EDT/📤️map-export/🦀️.rs:20-25` | yes, Structured JSON | tested (`EDT/🧪️tests/🔬️unit/🦀️.rs:356`) | none | `MAX_BYTES` = one-item max (`map-export/🦀️.rs:24`) |
| Editor `features:in` | `EDT/📋️constants-and-io/🦀️.rs:212-217` (JSON descriptor) | n/a | yes, but takes any producer's JSON, not a file | unverified | none | none |

## 2. Ranked gap list

### G1 · High · No UI import path for any gismap file
- Evidence: there is no `commands` directory under `G/✏️editor` (`find` returned none). The only import port is `features:in` (`EDT/📋️constants-and-io/🦀️.rs:212-217`), which takes a JSON `{positions,routes,regions}` descriptor from another producer and does not open a file. The file-picker import exists only for gisterrain (`EDT/🎮️commands/📂️local-file`, `importGeoJson`, `🌎️hub/🧩️compositions/🌍️gis/🧩️component/🔣️.json:11640`).
- Fix: add a `📥️import` command for gismap that uses the existing `local_file` flow, with an explicit size cap and format dispatch through `io_registry` for GeoJSON, JSON, TXT, DXF and DWG.

### G2 · High · Only JSON is reachable from the editor export
- Evidence: `play-app-editor/🦀️.rs:179-186` `export_media` handles `map:out` (JSON) and `artifact:out` (base64 pack) and returns `NotImplemented` for everything else. `map-export/🦀️.rs:20-22` declares only `export-media:map:out`, with `HostOnly` lane. The GeoJSON, SVG, PNG, DXF, DWG and TXT entries registered at `IO/🦀️.rs:236-243` have no UI route.
- Fix: add export commands per registered format (`export-media:map:geojson`, `:svg`, `:png`, `:dxf`, `:dwg`, `:txt`), each mapped to its `io_registry` entry, and surface them in the hub composition.

### G3 · High · No size limit on any gismap import
- Evidence: a grep for `MAX`, `limit`, `size` in `IO` and `EDT` finds only sqlite control limits and the export cap. `GEO:117-121` reads `deserialize_bytes` with no length check. `IO/🦀️.rs:34-93` `compose` passes the whole payload to every reader. The gisterrain siblings cap input (`local-file/🦀️.rs:11` 24 KiB, `import-elevation` 64 KiB), but gismap does not.
- Fix: add a `MAX_IMPORT_BYTES` constant per format, enforced in `compose` and in the editor command before parsing. Also add a feature-count limit in `Families::push` (`GEO:43-59`). The 24 KiB gisterrain cap is also too small for real GeoJSON files and should be revisited.

### G4 · High · Coordinate validation exists only in GeoJSON
- Evidence:
  - The reader and writer enforce finite values and the WGS84 range (`STDIO-GEO` `:289`, `:347-351`, `:94-95`). `GEO` relies on this.
  - The generic JSON import, `IO/…/json/rfc8259/any/🦀️.rs:8-17`, calls `GisMapSnapshot::from_value` with no range or finiteness check.
  - The generic JSON export, `IO/…/json/rfc8259/any/🦀️.rs:10`, and the registry entry `IO/🦀️.rs:171-178` have no finiteness check. A NaN in the map is silently turned into a non-finite JSON value, unlike the editor path, which rejects it (`EDT/📤️map-export/✅️validation/🦀️.rs:34`).
  - The mutation schemas contain no lon/lat range or `is_finite` checks (grep of `G/🧬️schema/🧬️mutations` returned no hits).
  - Consequence: lat 500 is accepted by mutations and by the JSON, DSL, binary and text imports, and fails only at GeoJSON export.
- Fix: validate in one place, the mutation layer (`create-position`, `create-region`, `set-*-property`). Reject non-finite values and out-of-range lon/lat there. Keep the GeoJSON check as a backstop.

### G5 · High · DWG is labelled AC1018 but written as AC1024; no third-party validation for DXF or DWG
- Evidence: gismap declares `ac1018` (`IO/🦀️.rs:187`, `:242`, and the `dwg/ac1018` leaves). The stdio drawing exporter routes `SemioDrawingFormat::Dwg` to the `v_ac1024` serializer (`✏️s/🔌️plugins/🗄️stdio/…/🖊️drawing/🚪️io/📤️export/🦀️.rs:89`), which writes `"AC1024"` (`…/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs:47`). The only DWG test checks `starts_with(b"AC10")` (`IO/🧪️tests/🔬️unit/🦀️.rs:64-69`). DXF and DWG are validated only by the gismap's own reader (`:55-69`).
- Fix: either write AC1018 deliberately, or relabel the dialect to `ac1024`. Add an independent oracle (for example LibreDWG or ezdxf) in tests. Until then, mark DWG output as unverified.

### G6 · High · Image export is unusable at geographic scale
- Evidence: `G/🧬️schema/🖼️drawing-bridge/🦀️.rs:119-125` sets `pad = 32.0` and a 256 floor in map units, which are degrees for gismap. A map spanning 0.05° gets a 256-unit canvas with all geometry inside about 0.05 units, so it collapses to a few pixels. The DWG/DXF world path (`:133-135`) uses the raw extent with no bound.
- Fix: derive the page transform from the data extent with an explicit fit (for example, scale to a fixed pixel box, with the pad in pixels, not map units). Add a test with a city-scale map that asserts visible marker pixels.
- Note: the PNG raster scale in stdio was not verified. The test at `IO/🧪️tests/🔬️unit/🦀️.rs:76-78` asserts a 256×256 preview, which fits 1 px per unit.

### G7 · Medium · Import errors are swallowed
- Evidence: each reader in `IO/🦀️.rs:51`, `:60`, `:69`, `:78`, `:87` is wrapped as `if let Ok(...)`, so the reason is discarded. The fallback at `:92` returns `"no source in a known read dialect"` with empty diagnostics. A malformed GeoJSON file is reported as an unknown dialect.
- Fix: collect each reader's `TextError` into `diagnostics` and return them with the error. Keep `Confidence::Low` for partial success.

### G8 · Medium · Antimeridian is not handled
- Evidence: a grep for `antimeridian`, `dateline`, `wrap` and `normaliz` in gis code finds nothing (outside tests). `STDIO-GEO:348` rejects any lon outside [−180, 180], so a feed that uses lon 190 for Pacific data fails outright. A polygon crossing ±180 is kept as a single ring with no split.
- Fix: normalise lon into [−180, 180] on import, and split rings that cross the antimeridian into two features, or refuse them with a clear diagnostic.

### G9 · Medium · Common GIS formats absent
- Evidence: the repo has no directory for GPX, KML, shapefile, GeoPackage, WKT, MBTiles or GeoParquet (`find` over `✏️s` and `🌎️hub`). The stdio plugin already provides:
  - CSV, `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv`, with an RFC 4180 standard, `🏅️standards/🔖️rfc4180`. gismap does not register it.
  - XML, `…/📰️xml`, which is the natural base for GPX and KML.
  - SQLite is only an internal snapshot codec (`IO/🦀️.rs:268`). It is not a stdio file kind, so there is no `.sqlite`/`.gpkg` import or export.
- Fix:
  1. CSV: add `stdio.csv` (rfc4180) import and export with `lat`/`lon` columns. Smallest step, reuses stdio.
  2. GPX and KML: add `stdio.xml` subsets for waypoints, tracks and placemarks.
  3. GeoPackage: build on a sqlite stdio kind. This is the largest item.
  4. Shapefile: lower priority.

### G10 · Medium · Third-party validation is thin for the non-GeoJSON formats
- Evidence:
  - GeoJSON: validated by the `geojson` crate, dev-dependency only (`G/🧬️schema/…/Cargo.toml:58-61`). This is good.
  - TXT and the text export: `ajv` plus a Python oracle (`hub/…/io-boundary/text-export.test.ts`). This is good.
  - DXF, DWG, SVG and PNG: validated only by the gismap's own readers or string checks (`IO/🧪️tests/🔬️unit/🦀️.rs:55-82`).
  - There are no negative tests in the io unit test file. Its test names (lines 55-182) are all positive round trips. Negative tests exist for sqlite and binary mutations.
- Fix: add malformed-input tests for GeoJSON, JSON, TXT, DXF and DWG (bad UTF-8, wrong type, unclosed ring, NaN, lon 500, empty polygon, oversize). Add a third-party oracle for DXF, DWG, PNG and SVG.

### G11 · Medium · Inconsistent JSON parsing
- Evidence: the generic JSON import uses `serde_json::from_str` (`IO/…/json/rfc8259/any/🦀️.rs:16`). The GeoJSON path uses the base lexeme-exact parser (`STDIO-GEO:141-142`). Large integers and floats can round differently between the two.
- Fix: use the lexeme-exact parser for every JSON import.

### G12 · Low · Latent panic in hex decode
- Evidence: `G/📝️text/📸️snapshot/🦀️.rs:93` runs `s[i..i+2]` on byte offsets. An even-length string with a multibyte character at an odd offset panics on the char boundary. The guard at `:90` only checks byte length. The function is `pub` (`:89`), and `dec_str`, `dec_ref`, `dec_child` and `dec_json` are defined at `:100-150`. No gismap caller was found, so the panic is latent. The same code exists in gisterrain.
- Fix: iterate over `s.as_bytes().chunks(2)` and decode with `from_utf8` on each chunk, or use `s.get(i..i+2)`. Add a test with `"a€"`.

### G13 · Low · Diagnostics lose their location
- Evidence: `TextSpan::at(1, 1)` is hard-coded in every diagnostic (`IO/🦀️.rs:300`, `:349`, `:356`, and the GeoJSON error helper). Users get no line or path for a malformed file. The GeoJSON error does carry a JSON pointer, which is dropped.
- Fix: carry the JSON pointer or byte offset into the span.

### G14 · Low · Unsafe pointer invariants in the ordinal map
- Evidence: `G/💾️binary/📸️snapshot/📦️pack/📚️ordinal/🦀️.rs:47` (`unsafe impl Send`) and `:123` (`unsafe { row.value.as_ref() }`). Safety depends on the source `Arc` outliving the view, which is enforced by convention in `:110-120` (the `ptr::eq` check at `:110`).
- Fix: review the lifetime argument, or replace the raw pointer with a borrow.

### G15 · Low · `unreachable!()` in the sqlite cell encoder
- Evidence: `G/🪶️sqlite/📸️snapshot/📏️cells/🦀️.rs:46`. The match is over an internal tag, so it is an invariant, not an input path.
- Fix: return a typed error to keep the invariant safe under future changes.

### G16 · Low · PDF is declared but not wired in the registry
- Evidence: `IO/🦀️.rs:9` lists `stdio.pdf` in `export_stdio_kinds`, but `entries()` at `IO/🦀️.rs:236-243` has no PDF row. The PDF route is composed at the hub root (`🌎️hub/🧩️compositions/🌍️gis/🦀️.rs`). Whether the hub exposes it in the UI was not verified.
- Fix: register the PDF composer in `entries()` so the list and the registry agree.

### G17 · Low · Silent feature loss in GeoJSON export
- Evidence: `EXPORT/geojson/🦀️.rs:51-54` returns a null geometry when `lon` or `lat` is missing, with no diagnostic. `STDIO-GEO` rejects a ring with fewer than four positions after closing, and that fails the whole export (`:108`).
- Fix: report skipped or null-geometry features as diagnostics, and skip a bad feature instead of failing the whole file, or make the failure explicit in the UI.

## 3. Checked and sound

- GeoJSON reader: no index panics. `position` requires length ≥ 2 (`STDIO-GEO:297`), polygons require a non-empty ring list (`:325`), and rings must be closed (`:332-334`). `GEO:78-95` indexes only after those checks.
- GeoJSON export validates finiteness, length and the WGS84 range (`STDIO-GEO` `:89-97`, `:111-131`).
- Editor JSON export is bounded (`map-export/🦀️.rs:24`) and rejects non-finite floats (`validation:34`).
- SQLite decode is limit-controlled (`sqlite/…/snapshot/🦀️.rs:23`, `cells/🦀️.rs:12`).
- Negative tests exist for sqlite and binary mutations.
- GeoJSON round trip is tested against the `geojson` crate, both ways (`IO/🧪️tests/🔬️unit/🦀️.rs:132-182`).

## 4. Not verified

- Runtime behaviour: nothing was built or executed.
- The stdio PNG raster scale (G6).
- The DWG and DXF encoders' correctness beyond the tests shown (G5).
- Whether PDF is reachable in the UI (G16).
- The default limits of the pack decoder (`PackDecodeOptions`, G3).
- Parser panics in the DSL text path (`parse_exact`).
- Whether the hub exposes any gismap export, beyond the component keys.
