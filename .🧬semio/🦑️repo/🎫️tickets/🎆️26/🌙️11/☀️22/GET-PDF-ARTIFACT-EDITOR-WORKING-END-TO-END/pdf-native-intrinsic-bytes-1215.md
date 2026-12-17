# PDF Native Intrinsic Bytes

Document ID halves and image sample rows use the Rust intrinsic byte codec and therefore enter native JSON as base64 strings. Native admission now decodes each through the shared strict `nativeBytes` helper, preserving the owned `number[]` model. Native transport schema declares strings for both fields. Native document and resource fixtures use base64; separate SQLite owned-model fixtures remain arrays.

The resource test first reproduced rejection of the base64 sample by the old array converter. After correction the document and resource suites passed 13 tests and 128 assertions, including independent SQLite export and import. The native transport suite passed 2 tests and 11 assertions, including AJV checks that native schemas accept strings and reject owned arrays. Tests used pinned local Bun because managed test admission was previously blocked by host memory pressure.
