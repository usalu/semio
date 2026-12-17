# Native Decoding Retirement Cut Audit

The failed `f1797585d779` source cut contained a `semio-framework-value-native-decoding-retirement` manifest that compiled `🛬️decode/♻️retirement/🦀️.rs` as a crate root, although the file expects its native decoding parent. In the live tree that separate manifest and all Cargo manifest references to the crate have disappeared. `🛬️decode/📦️packages/🦀️rust/🦀️.rs` mounts `🛬️decode/🦀️.rs` as `native_decoding`, and the latter mounts the retirement source as `retirement_loan`; its relative paths therefore have their intended parent context. No source was changed.

The live framework lockfile still contains an old package row and dependency edge; the fresh cut must settle its Cargo locks. This audit establishes the current source structure, not a successful Rust compilation. Existing retirement fixture tests remain in the native decoding test crate.
