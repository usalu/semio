# Native Retirement Crate Boundary

The retirement package selected the decoder's nested retirement module as its crate root. That source requires its decoder parent, private fields and inherent implementations, so compiling it independently produced the reported `super` and unresolved crate errors. The decoder already owns and exports these controls.

The three authored consumers now use the existing `native_owned::native_decoding` export, which they already depended on. The invalid package, project and framework workspace member were removed. The decoder manifest already registers the same native continuation test.

A repository search of Rust, Cargo manifests and project manifests found no remaining references to the removed package or workspace path. No build or Cargo metadata was run while concurrent builds were active. Generated Cargo lockfiles still contain stale package entries and require normal regeneration.

Cargo metadata independently loaded 569 packages from the authored framework workspace using `verify-decoder-owner.mjs` under the repository entry point. The retired package and its dependency are absent, and the native decoder still owns the `native-continuation` integration test. This check did not build or run the test.
