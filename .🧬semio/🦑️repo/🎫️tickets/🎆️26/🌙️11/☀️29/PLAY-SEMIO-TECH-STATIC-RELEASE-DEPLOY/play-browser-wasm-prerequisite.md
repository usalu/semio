# Play Browser Wasm Prerequisite

Play release wasm jobs target wasm32-unknown-unknown and require the wasm-bindgen version from Cargo.lock. The previous wasm-opt prerequisite prepares Binaryen but not wasm-bindgen. Added workspace:deps-browser-wasm alongside it; that target synchronizes the locked bindgen and browser Rust target. The separately managed Rustup toolchain requires and provisions both unknown-unknown and wasip2 targets, the latter used by component passes.

Release graph inference copies declared prerequisites into the orchestrator target dependsOn. The focused test exercises that inference with generator enumeration isolated, validates the prerequisite using Ajv and a language-neutral fixture, and confirms the setup target command. The test failed before the metadata change and passed afterward. No frozen lane or active process was modified.

The later wdiBpFz release established that flow also executes wasm-pack, which browser-wasm does not install. The release prerequisite is now workspace:deps-wasm. Its declared dependencies prepare wasm-opt and trunk before sync wasm installs wasm-pack and the locked bindgen; trunk setup prepares the unknown-unknown target. The focused inference test failed against the earlier metadata and passed after the correction, including the transitive dependency ordering. The earlier browser-wasm-only conclusion above is superseded.
