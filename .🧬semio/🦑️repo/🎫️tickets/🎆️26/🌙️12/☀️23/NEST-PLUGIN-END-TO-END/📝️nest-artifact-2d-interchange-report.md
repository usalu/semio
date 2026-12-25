# nest2d interchange (SVG, DXF, CSV, report)

`$IO` = `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io`

## Done

- `$IO/🔁️interchange`: shared modules (error, geometry, xml, fields, assembly, layout, report), tests, fixtures, goldens, Python oracle, Rust oracle crate.
- `$IO/📥️import/🧩️deserializers/🗿️artifacts/{🎨️svg,📐️dxf,📊️csv}/…/🦀️.rs`
- `$IO/📤️export/🧵️serializers/🗿️artifacts/{🎨️svg,📐️dxf,📊️csv,🔣️json,🔤️txt}/…/🦀️.rs`
- `$IO/📇️routes/🦀️.rs`: written, NOT declared, never compiled.
- One edit in a schema-owned file: `$IO/🦀️.rs` declares `pub mod interchange`.

## Evidence

- `python3 nest2d-interchange-harness.py` (plain rustc, real schema types with derives stripped, no framework crates): 9 passed, 0 failed, 0 warnings.
- `python3 $IO/🔁️interchange/🧪️tests/🔮️oracles/🐍️.py`: 5 passed (stdlib csv, json, ElementTree on the goldens; DXF checked there only by group pairs).
- Fleet cargo check: refused, `no-cut` (blocker g1-m01-23).

## Still to run (queue closed)

1. `SEMIO_BUILD_MODE=prototype repo cargo test --manifest-path "$IO/🔁️interchange/🧪️tests/🔮️oracles/📦️packages/🦀️rust/Cargo.toml"` (third-party `dxf`, `csv`, `kurbo`, `roxmltree`, `serde_json`; never compiled, the first attempt was stopped while waiting for capacity).
2. `repo cargo test` for `semio-s-artifact-nest-2d-v1` under the shared lock (interchange tests inside the real crate).

## Missing

- Route registration. `serializer_entry` and `deserializer_entry` need `ArtifactNativeSnapshot` for `Nest2dSnapshot`, which the schema crate does not implement (see `🧩️puzzle/◻️2d/…/💾️binary/📸️snapshot`). Then in `$IO/🦀️.rs` add `#[path = "📇️routes/🦀️.rs"] pub mod routes;` and set `entries: routes::entries()`.
- `export_stdio_kinds` / `import_stdio_kinds` / formats in `artifact_kind()` are still empty.
- No editor or MCP command calls the report yet; it needs a language, so it has no io route.
- Exporters return a whole `String` without progress or cancellation (importers have both).
- DXF export turns cubics into polylines within 0.01 mm (R12 has no spline). Rational or degree > 3 SPLINE import is sampled, with a warning.
- Placements are not imported from SVG or DXF, only parts and stock.
- DXF round trip keeps outlines, holes, ids and quantities, not the other part attributes.
