# Note camera native default

NoteCamera.zoom uses the same default_zoom helper for serde and value receiving. The live helper returned 1.0 but was not const, incompatible with NativeReceive path-default expansion. It is now pub const fn with the same signature and value; the attributes and callers are unchanged. The live source SHA-256 after this change is 7f822e4017762296fe2bb0adbae6a3884e119e3541130cbbb6b21fc73a51682f; before was 17e9beaa5adf69733265e5121cf1a858d8c826a2e8098e010b2dd54bffe62812.

The directed-port source remains accdb9a8f9d10300ed6113d775b3d2cf8e70df9a8e9f37afba391ac8ba39fc42. Its FromValue derive expands a missing default_text field to String::from(text), retaining the exclamation-mark default. DSL owned receiving only consumes dsl attributes and requires nonoptional fields, so its missing-field behavior is unchanged by the value annotation.

The focused noncompiler tests passed 2 tests and 17 assertions (20261228T151022579Z-47599-ypqmte); Note before-change red was 20261228T151005796Z-47125-pg2msn. These inspect source and independent data oracles; Rust compilation and runtime receiving tests remain pending.
