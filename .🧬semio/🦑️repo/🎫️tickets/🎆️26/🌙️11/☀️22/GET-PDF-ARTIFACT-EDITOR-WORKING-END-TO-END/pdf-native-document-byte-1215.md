# PDF Native Document Byte Admission

The embedded-file native wire field uses the Rust byte codec (base64); the owned TypeScript model uses `number[]`. The metadata mapper now decodes that wire field using the shared `nativeBytes` helper. The SQLite document suite explicitly asserts the decoded bytes `[0, 255]` and verifies the owned document through SQLite export, import, editing, bounds, and integrity.

The document suite passed all 8 tests and 59 assertions with the pinned Bun runtime. `repo test-file` was initially held by host memory admission and cancelled; the pinned local fallback ran the tests. The shared wire fixture briefly reverted to an array under concurrent activity and was restored to `AP8=`; recheck it if the suite regresses.
