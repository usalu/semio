# Puzzle Create Node Preparation Boundary

The managed prewarm reported three E0433 diagnostics in `✏️editor/🧰️kit/↩️inverse-receiving/🦀️.rs`, `📸️candidate-receiving/🦀️.rs`, and `📦️create-output/🦀️.rs`, plus E0432 in the latter: `schema::preparation::create_node_preparation` was absent from the `semio-s-artifact-puzzle-2d-text-inverse` mirror. The independent `forward_original_value_reply` failure belongs to another change.

The text-inverse mirror now explicitly re-exports `create_node_preparation` from the existing canonical mutations crate. The canonical `🧬️mutations/🟢️node/🌱create-node/🎮️prepare/🦀️.rs` now mounts its already-existing public `↩️inverse/🦀️.rs` module, which supplies the inverse cursor; its candidate module and disposition were already public. Both changes preserve the original type owners and avoid duplicating implementation.

The language-neutral fixture and source-coupled `puzzle-create-node-boundary.test.ts` were red before each missing export was corrected. That test and `puzzle-text-inverse.test.ts` now pass: two tests and 57 assertions, with a SQLite fixture oracle. A two-crate pinned-rustc oracle compiled the actual inverse source with stub dependencies into a provider rlib, then compiled the exact re-export and all three unchanged consumer imports; it does not compile the complete real crates.

Normalized Wasm source closures remain below their unchanged caps: canonical mutations 30 files, 257,780 bytes and 3,299 active lines; text-inverse 20 files, 253,230 bytes and 3,430 lines. No heavy build was run. Generated oracle files were removed. The active build remains the authoritative whole-crate check.
