# Puzzle Component Lock and Artifacts

The component manifest belongs to workspace `🌎️hub/Cargo.toml` and lock `🌎️hub/Cargo.lock`. Full `cargo metadata --offline --locked --format-version 1` completed successfully through `repo capacity run` with 1200 MB; no lock change or build was needed. Cargo identifies `semio-hub-puzzle-component` version 0.1.0, target `semio_hub_puzzle_component`, crate type `cdylib`. Its manifest declares component package `semio:puzzle` and disables wasm-opt in its wasm-pack profiles. Metadata's configured target directory `.cache/b/r/m/u/l/d/t` does not currently exist.

The repository nightly compiler is rustc 1.99.0-nightly (2026-07-19, host x86_64-unknown-linux-gnu). Its toolchain contains rustlib directories for both `wasm32-wasip2` and `wasm32-unknown-unknown`; directory presence establishes availability of target libraries, not a successful build.

The browser prototype's `wasm-packages/d30e56a055ea2d5bde08382c` contains `semio_puzzle.js`, declarations and a 299,249,966-byte `semio_puzzle_bg.wasm` dated November 27. The prototype also contains framework editor, surface and node-graph WASM packages. The prototype `modules` directory contains shard and vendor only; the ticket generated tree search found no Puzzle component WASM or `.descriptor.semio`. The staged engine binding is not evidence that the current component has been built or published.
