# Sealed a scoped transition comparison

The release guest fails in `semio-os-store-engine-derived`: `transition-candidate.rs` requires `semio_os_spr::causal::ScopedTransitionRowComparison`. In sealed a, the owning causal crate already defines and exports that type, but the intermediate replication facade does not reexport it. The OS SPR crate reexports the facade causal module.

Live `🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/🦀️.rs` now adds the missing scoped type to that existing reexport. SHA-256: live `86a5d28e6aa1dc6290f11dd33723002b095b5b702ffeaccaf95d55e31003ae9c`, sealed a `47a172cb2399aa8153ac1e4d497153b2175eb95a9791b0f3449f42bfe7975bb0`. The causal crate root and `transition-row-comparison.rs` are identical in live and a; the latter exposes the `new` and `advance` signatures used by the caller. The older y cut does not contain these paths.

A fresh source cut incorporating the live facade export is necessary; the sealed a cut remains immutable. No source was changed in this investigation and no Rust compile was run.

The live facade was subsequently compiled with actual nightly-2026-07-20 Rust metadata generation, using the exact protocol identity consumed by the sealed a OS SPR artifact, its `deflate` feature, and all 25 direct cached prerequisites selected by their stable crate hashes. Run `20261229T192730102Z-43778-2y0rna` passed. The live facade differs from a only by the scoped type reexport; the source hashes above were rechecked. This proves native metadata typechecking of that facade against the actual cached owner, not the downstream Store compile or wasm guest. No cached artifact was modified.

A further inspection of the exact sealed a SPR dependency metadata found nine cached crates in its closure tied to the old protocol stable crate identity, including OS VCS, pack, channel, command, and history. Reusing these with the new facade metadata would mix Rust crate identities; a faithful SPR and Store consumer check requires rebuilding the affected closure. The independent probe stopped at that boundary rather than creating a synthetic success. Neither root nor hub lockfile was modified.
