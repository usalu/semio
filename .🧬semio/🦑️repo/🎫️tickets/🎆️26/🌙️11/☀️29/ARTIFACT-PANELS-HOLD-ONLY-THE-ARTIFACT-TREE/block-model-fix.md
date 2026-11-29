# Block 2d/3d/5d model compile fixes

- `RetireOwned` derived on the 2d/3d/5d snapshot roots and their nested records, and on the eight shared plugin records in `🧱️block/🧬️schema/🧱️document-fields` (the plugin test already asserted it).
- 3d sqlite snapshot admission/preflight/host: `crate::snapshot::` replaced by `crate::sqlite_snapshot::` (the module is mounted under that name in the model crate).
- 3d: `default_arrangement`/`default_spacing` moved from the artifact lib into the model crate beside `Block3dWindowView`, where the derive resolves them (cause of the never-type-fallback error).
- Unverified: no build run; 2d log held no errors.

## Follow-ups
- Retirement modules of 2d/3d/5d mounted in the model crates (`📸️snapshot/🦀️.rs`) instead of the schema crates; own derives removed.
- 2d/3d/5d mutation enums: all variant types imported (3d and 5d lacked the five `representations-2` leaves; added).
- DAG `DagSnapshot::retire_decoded` is the production failure-cleanup hook of `FromValue`; it now retires field-wise through `FromValue::retire_decoded` (as the derive does) instead of driving a cursor with `semio_os_store_test_support`.
- Scan of all plugin library crates for non-test use of dev-only test crates found no other case (md's allocator use is inside a `#[test]`).
