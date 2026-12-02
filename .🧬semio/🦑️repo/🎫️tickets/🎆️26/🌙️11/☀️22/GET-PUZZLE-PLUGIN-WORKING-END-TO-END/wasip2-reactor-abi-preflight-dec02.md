# WASIp2 reactor ABI preflight

The prior successful lane holds WASIp2 rlib and rmeta for `semio-plugin-reactor-turn` fingerprint `08746384e5573366` (10:54 UTC), `semio-plugin-reactor-wit-bridge` fingerprint `635d214ce5e843d4` (10:59), and `semio-plugin` fingerprint `5ebbce5fc5c380bc` (10:59). Current `ReactorTurnState` source was modified at 16:47, the current WIT bridge at 16:19, and the WP4 reactor macro at 16:25. The retained graph predates the new API and cannot establish that its exports or generated macro calls typecheck. The separately retained linked guest is an older component and likewise cannot establish current ABI correctness.

The narrow meaningful current type chain is `semio-plugin-reactor-turn` (current `ReactorTurnState` and turn functions), then `semio-plugin-reactor-wit-bridge` (its actual bridge is gated to wasm32/p2), then the `semio-plugin` facade containing its reexport and WP4 macro, then the real `semio-hub-puzzle-component` macro invocation. Checking the facade alone does not expand the downstream invocation. An exact ad hoc replay would need freshly compiled metadata for each changed owner and all exact matching transitive dependency fingerprints, plus a real invocation and correct WASIp2 target/toolchain; no such current chain or safe independent replay was established. The separately named `semio-hub-puzzle` is not the component owner.

The actively checking `builder/lane-wasip2` was only inspected read-only: no Cargo lock was acquired and no lane output changed. The broad in-progress ABI check remains the authoritative pending verification. No build was started by this audit.

## Warm target evidence

The retained WASIp2 check output for `semio-framework-actor-retained-context/e4b9efd46d05eae3` includes 243,114 bytes of Rust metadata and a completed Cargo fingerprint. Its dependency file records the live actor return implementation and its mtime predates the successful fingerprint. This is target-side compile evidence for the prepaid return storage, alongside its separate executable native tests. It does not cover the generated reactor ABI.

At the production `semio-hub-puzzle-component` root, the last linked Cargo graph contains 1,353 units. A conservative dependency-file freshness traversal found 151 first-party source-newer units and 948 affected dependents. These are counts from the previous artifact graph, not the current check that reused and rebuilt parts of it. Four Rust compiler invocations on the ABI files with old externs would not certify the current shipping graph.

## Exact crate identity boundary

The last retained reactor turn fingerprint `08746384e5573366` and the latest runtime-ops check fingerprint `0b20c…` point to different lifecycle and Job dependency checksums. The former selects lifecycle `1751aa…` and Job `d66851…`; the latter uses `7db8ef…` and `b8f837…`. These crates supply the actual `PluginRuntime` and `StepContext` types crossing the proposed ABI command. Inserting the checked runtime-ops artifact into the old reactor command cannot validate that ABI. The warm Cargo attempt reached command routes without completing their current fingerprint. The selected 1,353 library outputs in the old component graph exist. The remaining 17 unresolved identities are non-library build-script outputs, and replay would have to reconstruct the corresponding build environment.
