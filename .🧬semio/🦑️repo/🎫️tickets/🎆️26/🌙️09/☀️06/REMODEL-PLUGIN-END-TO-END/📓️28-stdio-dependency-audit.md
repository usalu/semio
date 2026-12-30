# 🧭 Remodel release stdio dependency audit

Private R `🌎️hub/Cargo.lock` has this shortest path, corroborated by ordinary `[dependencies]` in each manifest:

`semio-hub-remodel-component` → `semio-hub-remodel` → `semio-s-artifact-remodel-remodeling` → `semio-s-artifact-remodel-remodeling-io` → `semio-s-artifact-stdio-ply` → `semio-s-artifact-stdio-txt` → `semio-s-artifact-stdio-txt-tests`.

The last name is misleading: `🔤️txt/🦀️.rs` unconditionally reexports its `TxtApps`, artifact definition, contribution, formats, native codecs and IO registry. Its `🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🦀️.rs` defines actual Editor and Viewer app composition and exports the runtime mirror. The dependency is therefore not safely removable or `cfg(test)`-gated as a whole. Its oracle and test-support dependencies are declared as dev dependencies, distinct from its production library dependencies. Cargo compiling a library does not establish that its test functions execute or that every function survives linking.

The clean potential boundary is to move actual runtime composition, codecs and registration into a correctly named runtime library, with actual laws/oracles remaining test-only, then validate consumers and generated artifacts. No existing safe release feature boundary was established, nor any compile-time or binary-size saving measured. PLY also declares an `io-registry` library from a tests directory as an ordinary dependency; its runtime role needs separate inspection. No code or build was changed.
