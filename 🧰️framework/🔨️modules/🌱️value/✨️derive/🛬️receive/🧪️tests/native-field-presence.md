
## Typed field receiver factory

A native receive slot now accepts a factory whose associated receiver is statically constrained to publish its exact field type. Its default factory delegates unchanged to the original type's NativeReceive implementation; authored factories may select a different receiver without altering the pending owner, field offset, default, or retirement type. Record slot sharing keys include both field type and factory.

The first production route is GltfAsset extras and extensions: GltfJsonPresence selects NativeMappedReceiver from GltfJson to Option<GltfJson>, so present null remains Some(Null) and a missing field still uses the Option default. The native funded asset test covers missing, null, boolean, and early cancellation against serde_json object lookup. Camera and other fields have not yet been migrated.

Seven edited Rust sources passed tree-sitter parsing. Full Rust compilation and funded execution remain unverified due to insufficient build capacity. A standalone rustc metadata probe was unexpectedly assigned a 3584 MB reservation and cancelled; blocker_report failed because its event log was corrupt.
