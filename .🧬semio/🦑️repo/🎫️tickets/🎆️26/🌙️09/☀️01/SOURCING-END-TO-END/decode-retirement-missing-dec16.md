# Missing Decode Retirement Package

The framework path for `semio-framework-value-native-decoding-retirement` is absent. Two manifests reference it: production `🚪️io/⏱️control/📦️packages/🦀️rust/Cargo.toml` and the JSON companion test manifest. No matching package declaration appeared in the bounded framework module manifest scan. The production control manifest causes Cargo to resolve the path even though the direct Rust import found in its tree is in `🧪️tests/🦀️.rs`, where the retirement API participates in receipt and cleanup behavior.

The decode subtree's `🫴️recipient/🔁️continuation/🦀️.rs` references `crate::NativeDecodeWithRetirement`, but the bounded decode Rust scan found no definition. All direct regular, dev and build path dependencies in the 23 existing decode manifests resolved to manifests during inspection; that does not verify Rust module closure, conditional dependencies, or the whole Hub graph. No Cargo invocation or product edit was performed.

## Live Recheck

At 00:33 Berlin on December 17, the retirement source directory exists with `🦀️.rs`, close and continuation children, tests and a Rust package project declaration, but still no expected package `Cargo.toml`. IO control and JSON companion still name that missing package. The retirement source uses `super::NativeDecodeControl` and private decoder internals, so it is authored as a module and is not established to work as an independent crate root. Current `decode/🦀️.rs:240` mounts only its continuation child; a bounded framework Rust scan did not find a definition of `NativeDecodeWithRetirement`. Adding a manifest alone is therefore not established to close the API or ownership boundary. The launcher owns the repair; this inspection made no product edits or Cargo runs.
