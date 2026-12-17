# Play WASM Duplicate Jobs

In sealed source `19eb11457bd6`, the outer Surface, Editor and Node Graph WASM prerequisite targets and final `surface-wasm`, `editor-wasm` and `graph-wasm` jobs invoke the same owner scripts. Each calls the repository WASM provider. The release phase schema declares a resumable output only for `flow-wasm` and explicitly says the other WASM jobs always run. Flow is a separate final-stage job, not one of those outer prerequisites.

The provider proceeds through `buildWasmWebV1` before staging the captured package in Products; it does not first adopt an existing Products publication. It requests a compiler lane with unit cache disabled, creates a fresh Cargo target directory, runs the build and republishes. The persistent compiler build directory may still permit some Cargo reuse, so this establishes a repeated job and build invocation, not that every Rust unit necessarily recompiles.

The three Products destinations are selected by build mode and a hash of the source-owner path. The path alone does not establish that the existing bytes match the nested source cut, toolchain, selected target, profile, features and recipe. A safe shared custody design would issue one authenticated source-and-toolchain keyed WASM production receipt for both the outer target and final job, verify its complete Products output witness under the managed reader lease, and run any required consumer-specific validation before accepting it. It must fall back to the existing producer when any key or output proof differs. Merely adding the owner paths to the current Flow phase-output list would not prove equivalence of the two source cuts or keys.

This is a read-only source audit. No build, source policy or managed store was changed.
