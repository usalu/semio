# Raster SQLite owned test migration

The shared test helper already provides the receiving pattern in `🧰️framework/🔨️modules/🧪️test/🛬️original-snapshot-owners/🦀️.rs`, bottom `received`, `decode_native`, `encode_native`, `settled_io`, `export_sqlite`, and `import_sqlite`. It allocates `None`, supplies `&mut output`, validates both `RetainedWorkOutcome.result` and the terminal `Option<Result<…>>`, and the `with_decoding`/`with_encoding` scope closes installed retirement owners. Prefer these helpers for every affected Raster SQLite call; current `🪐️space` SQLite snapshot test is a migrated explicit-output neighbor.

For success, the mechanical replacements (with the existing `control` and real schema/dialect) are:

```rust
let database = original_owners::export_sqlite(&p, RASTER_DOCUMENT_SCHEMA, &d, &payload, &mut control).unwrap().value;
let native = original_owners::import_sqlite(&p, RASTER_DOCUMENT_SCHEMA, &d, database, encoding, &mut control).unwrap().value;
let snapshot = original_owners::decode_native::<RasterSnapshot>(&native, &mut control).unwrap();
let encoded = original_owners::encode_native(&snapshot, encoding, &mut control).unwrap();
```

For cancellation, foreign dialect, and other expected rejection cases, assert `.is_err()` on the corresponding helper's returned `Result`, retaining the existing progress callback and limits. Do not equate transport `turn.result` success with a successful terminal or drop a terminal error. Keep existing `Owner`/`retire_raster_snapshot` handling for successfully produced Raster values; preserve input database ownership as expected by `import_sqlite` (consumes it). This is a source-derived proposal only, not a compiled or passing fix.
