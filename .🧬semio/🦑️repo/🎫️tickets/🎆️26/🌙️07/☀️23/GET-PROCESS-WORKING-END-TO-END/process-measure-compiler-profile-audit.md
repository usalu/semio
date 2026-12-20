# Measure Compiler Profile and RSS Attribution

Run `wnmKR1J` Cargo unit graph records `wasm32-wasip2`, prototype, opt-level `s`, thin LTO, 16 codegen units, debug info 0, and incremental disabled. The target Cargo configuration supplies `-Z threads=0`, `-Z share-generics=yes`, and wasm link arguments; the raw Cargo log does not show the complete rustc command.

The native build admission wrapper reports the `wait4` max RSS of the rustc child in its done event (`🏗️native-build/🎟️admission/🦀️.rs`, wait4 and report). It is not the sum of separately scheduled Cargo units. Parallel LLVM codegen threads share that process RSS; the measurement provides no phase or thread breakdown, so it cannot establish that parallel codegen caused the peak.

`.cargo/config.toml` already has package-scoped profile overrides for named BIM packages with `codegen-units` and `opt-level`. Such an override is a zero-touch scoped experiment, but it changes codegen partition count and does not by itself establish a cap on simultaneous LLVM workers or prove reduced memory. The Cargo jobserver growth control manages the shared build pool rather than a demonstrated per-package cap. No existing scoped per-crate codegen-concurrency control was established. Test any candidate under the governed measured build and check its actual effective profile.

At inspection, Cargo had emitted the non-fresh measure-records artifact, but no machine-recipes or records compile line or artifact had appeared. No build was started.
