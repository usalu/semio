# Native IFC blank-to-wall retained behavior

The ordinary `editor-behavior` harness now includes `blank_details_retained_edits_preserve_wall_identity`. It obtains the genuine IFC4.3 blank and Details creation template, runs the retained command path to append a Cartesian point, then uses the real wall variant to retype that record. Its expected contract compares the positive Express ID across both operations, validates the GlobalId format and applies the inverse diffs to restore each preimage. Shared input is in the owning `tests.json`.

- Guarded source edit `20261229T161153103Z-57950-6s2ghk`.
- Rust grammar accepted the exact test source `20261229T161301999Z-61017-awu1um`, SHA-256 `6b5ccfc5025dc9f2157200a27f5d8175290ecad55d423532ff97da03d7345657`. This was a parser check.
- The independent WebIFC 0.0.81 contract case used the same fixture and checked blank, inserted point and wall source records, a stable Express ID and the 22-character IFC GlobalId. One test and ten assertions passed `20261229T161310051Z-61405-i8nzra`. It does not execute Rust control events.
- The Rust behavior harness still awaits execution after compiler capacity is admitted. No Hub space, authenticated editor or publication was exercised. The source-at-head receipt and pre-join driver requirements remain under [seed custody](native-ifc-prejoin-probe.md) and [the actual native owner inventory](native-seed-proof-inventory.md).
