# Store literal-path preflight

A read-only textual scan of `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store` found one missing target among 634 literal `#[path = "…"]` references:

- `⚙️engine/🔭️derived-replay/🦀️.rs:65–67` declares `replay-census.rs`, which is absent beside the owner. It is gated by `#[cfg(feature="replay-census")]`, so this does not establish a default-feature failure. The corresponding 9ab852a53fb6 owner has neither this declaration nor that leaf; the snapshot is not a source for its contents.

There is an adjacent feature-wiring issue: `⚙️engine/📦️packages/🦀️rust/Cargo.toml:25` declares `replay-census = []`, while `⚙️engine/📥️lifted/🏪️store/🦀️.rs:13–14` conditionally reexports `semio_os_store_engine_derived::replay_census`. The dependency does not request the derived crate’s separately declared `replay-census` feature, so enabling only the engine feature does not activate that module. The OS package’s `mutation-testing` feature forwards to the engine feature. No Cargo invocation was run; feature unification from other selected dependencies can affect the actual error, and the mounted hydration regression’s feature selection was not established here.

All 664 direct literal `include!`, `include_str!`, and `include_bytes!` paths found in the same tree existed at inspection. This is a textual, time-specific scan, not a Rust parser or a guarantee of build success: dynamic paths, macro expansion, generated files, feature resolution and nested-inline-module path semantics were not evaluated. No other literal missing leaf was observed. Replication command ingress was outside scope. No source was changed and no Cargo build was started.

## Replay census peer recovery

Authenticated g1-m08 supplied the missing derived replay census leaf (SHA-256 `cefa19254e43bc82f5c7947bb04eb59e70f4389230a184bbe9064fd7b9ca8423`). Immediately before recovery, the live derived owner and its manifest matched the peer hashes `f920f3b5e81561b42e2c124a85d35d639fcfcb4c753028d8e8f8d59e6ba1bd59` and `1e6b8ae7de96852d2f34c69869a1bddeda0e7732ba257f8b824acfc6c2d72b5a`. Restored the leaf exclusively and forwarded the engine feature to `semio-os-store-engine-derived/replay-census`; the resulting engine manifest SHA-256 `d14c3704f20b72c7495cd331b3d2c8d4a6470d7e7c3d9d11b0446627a1bda5c6` matches the peer and differs from the preceding live file solely in that feature value. No build was run.
