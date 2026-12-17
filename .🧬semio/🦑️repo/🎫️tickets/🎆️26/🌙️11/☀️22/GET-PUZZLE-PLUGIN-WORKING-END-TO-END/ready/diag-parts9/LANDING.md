# Diagnostic parts 9 (limit 8 to 9, nine-part law)

Save each file once after its base md5 matches (md5 of the live file must equal the `.base.md5`):

- `diagnostic.new.rs` to `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🦀️.rs` (only change: `RETAINED_DIAGNOSTIC_PARTS` 8 to 9)
- `details-tests.new.rs` to `.../⚠️diagnostic/🧪️tests/🪧️details/🦀️.rs` (new test `diagnostic_nine_part_message_with_four_slots_equals_format`)
- `details-fixture.json` to `.../⚠️diagnostic/🧪️tests/🪧️details/🧫️fixtures/🔣️.json` (new `nineParts` entry)

Scratch run: original-diagnostic 22 passed. No quote depends on the part count: the spec only adds one `RetainedDiagnosticPart` slot, and `start_demand` quotes `size_of::<RetainedDiagnosticSpec>()` at run time.

Two nine-part laws share the fixture entry `nineParts`:
- `diagnostic_nine_part_message_with_four_slots_equals_format`: two text details and two number details, empty row target list. RUN in scratch (diag16-4, original-diagnostic 22 passed).
- `diagnostic_nine_part_message_with_two_target_ids_and_two_number_details_equals_format`: ids as `Target(0)`/`Target(1)` (kept in the row targets), floats as `Detail(2)`/`Detail(3)`, the form 2D uses. NOT RUN.

The scratch work-grant and same-source-receiving runs for the 9-part version were cancelled. Check right after landing: the retained package's four targets, i.e. `original-diagnostic` (expect 23 incl. both nine-part laws plus the earlier ones), `original-work-grant`, `same-source-receiving` and the lib (`--manifest-path` of `🧳️retained/📦️packages/🦀️rust/Cargo.toml`, 2000 MB).
