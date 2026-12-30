# 📓 note-guest

## 2026-12-24 schema sqlite failures (`note-io-test.log`, filtered run: 23 passed, 2 failed, 57 filtered out)
- Neither failure comes from the widget block or the changed fixture: the failing code paths (native decode, SQLite reconstruction) did not change apart from the widget arms.
- `controlled_native_owner`: the codec's native decode never applied `max_value_bytes`. Fixed: `decode_sqlite_snapshot_record_receiving` plus a `DecodeNative` value forecast. Not yet verified by a run. The 2026-09-30 receipt for Note (9 tests, 7 passed) failed two tests, and this one was not among them.
- `full_concrete_backing` (open): at `ReconstructSnapshot` the caller ledger admits 131562 of 1496087 requested bytes. `from_sqlite_database` uses the unadmitted `validate_sqlite_database_schema`, `BTreeMap`/`BTreeSet`/`Vec` growth and `RetainedOrderedMap::cold_insert`. The September receipt shows this test failing one phase earlier (`ProjectSnapshot`), so reconstruction was never shown green. A fix needs a controlled insert on `RetainedOrderedMap` in the framework and a rewrite of the Note reader on `RowIndex`/`Reconstruction`/`validate_sqlite_database_schema_controlled`.

