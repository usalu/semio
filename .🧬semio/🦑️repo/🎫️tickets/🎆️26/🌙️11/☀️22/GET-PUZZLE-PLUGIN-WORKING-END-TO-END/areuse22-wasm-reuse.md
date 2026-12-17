# Puzzle wasm build recompiled everything per run

Root cause: `buildWasmWebV1` (wasm-build/🟦️.ts) took `CARGO_TARGET_DIR` from `createWasmCaptureDirectoriesV1`, which did `mkdtemp(<artifactDirectory>/wasm-cargo-)` per run and `rmSync` it in the finally block. Cargo fingerprints, deps and incremental state were therefore always empty (0 restored, 483 compiled).

Fix: the cargo target is now persistent and deterministic: `wasm-cargo-<16 hex sha256 of [componentDir, mode, ...cargo args]>` (`wasmCargoTargetKeyV1`), created with mkdir -p and never removed. Only the package (wasm-bindgen output) capture stays a per-run temp dir and is removed. The retained-sources witness dir is now `<packageOutput>-sources` (it uses a non-recursive mkdir, so it must stay unique per run).

Files: wasm-build/🔁️proof/🟦️.ts, wasm-build/🟦️.ts, wasm-build/🔁️proof/🧪️tests/🟦️.ts (test: same key gives same target, different mode differs, package capture always fresh).

Needs SEMIO_REPO_SEAL=promote to take effect. Not verified by a real build. Concurrent runs of the same key are serialised by the cargo build lease (targetDirectory) and cargo's own lock.
