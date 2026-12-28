# Wasm fleet placement audit

The repository Wasm builder requests a compiler lane with unitCache:false. The lane contract explicitly documents false for private target directories; Wasm allocates a private cargoOutput, overrides CARGO_TARGET_DIR for that run, and removes it after capture. No history was found here establishing a more specific rationale.

The compiler store independently sets SEMIO_UNIT_CACHE_ROOT and, if its sealed shim can be created, SEMIO_UNIT_CACHE_WRAPPER. The subsequent artifact admission sets RUSTC_WRAPPER to that shim and SEMIO_UNIT_CACHE_INNER to [scheduler,rustc] when both exist and SEMIO_UNIT_CACHE is not off; otherwise it runs scheduler directly. Post-link shim only adds PATH/tool variables. Therefore unitCache:false alone does not establish that the fleet-aware wrapper is absent.

Unlike unitCacheEnvironmentV1, artifactCompilerEnvironmentV1 does not add lane/root, focus, slots, toolchain, workspace or remote-cache settings. The wrapper defaults lane d and zero slots, derives toolchain identity, and may derive a checkout frame; remote cache preparation requires SEMIO_REMOTE_CACHE_ENDPOINT and uses SEMIO_UNIT_CACHE_WORKSPACE_ROOT if present. Remote execution has its separate workspace/fleet-facts resolution. The log shows shared fleet cache unavailable and local growth waits, but does not establish whether the shim ran or why placement failed.

The existing final-placement line is bounded but only emitted for finals mode, not pin. The unit event journal at the cache root's configured events directory records crate, event and reason; offload journal records outcome/decline without dumping process environment. TRACE_KEYS can include compiler argument strings and is not needed. Confirm shim existence, off flag and bounded events in the issued child before changing behavior.

A safe evaluation of lane cache enablement needs focused environment-chain tests and a private-target integration test covering fingerprints, source proof, lane custody and publication/recheck before comparing actual fleet placement. Simply flipping the flag has not been validated; no changes or build were made.

The bounded current compiler journal is /Users/ueli/.l/3f08/x/p-16c1dec9/m/u/x/d.jsonl (the reserved pooled lane was pb391b7; no lane cache environment means wrapper defaults to d). Its adjacent offload journal records pin-failed/no-endpoint, no fleet checkout known, for Surface and its final component. Parent independently observed the sealed rustc wrapper in Cargo command lines.

The Wasm compiler environment now binds SEMIO_WORKSPACE_ROOT to the issued originalRoot after merging held source metadata, without altering the selected snapshot or unit cache settings. Neutral SQLite-backed live/held/ambient-override tests pass (1 test, 7 assertions). This addresses fleet discovery; actual remote placement remains unverified until the owner runs the build.

Review refinement: workspace binding occurs after the unchanged source-sensitive compiler policy selection, so policy/tool resolution still sees the original inherited environment. The compiler child alone receives the issued live origin. Portable fixture paths and focused test pass.
