# Bounded header-key SQLite and extracted Rust check

`🗑️generated/bounded-json-header-key/key-extracted-fixture.rs` contains the exact staged `name_index`, `initial_dispatch`, `comparison_work` and `compare_scalar` methods from source SHA-256 `bc7409e8e9a010b4e41c4b81381cada8432daf11f3f012e11cd62baec02ec8f5`. Independent SQLite JSON decoding and exact string joins produced the 20 expected cases in `sqlite-cases.json`, including canonical and escaped names, Unicode/unknowns, shorter/longer prefixes, eight custom names and duplicate-first selection.

The managed Rust compile run `20261212T200045589Z-75979-svazig` succeeded and execution run `20261212T200054635Z-76192-s3ngnz` passed two tests. Every modeled comparison quote was ≤7 child Work; one underfunded comparison preserved the local mask, and an eight-candidate comparison split after four candidates with the scalar index unchanged.

This is a leaf extraction, not the actual original JSON character decoder, source-issuer checks, RetainedAllocationEffect receipts, cancel/close implementation or a native Cargo run. The escaped case uses SQLite to decode before feeding the extracted classifier. The cancellation assertion models stopping after the partial mask; it does not exercise production retirement. Those are addressed by the separately running native test. No live source or overlay changed.
