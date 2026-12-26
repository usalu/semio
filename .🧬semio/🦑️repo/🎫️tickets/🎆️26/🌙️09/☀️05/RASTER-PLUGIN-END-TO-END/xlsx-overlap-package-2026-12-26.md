# XLSX overlap package restoration

The XLSX workspace declared the overlap member while its Cargo manifest was absent. The real `📏️overlap/🦀️.rs` and `growth.rs` remained mounted directly by the vocabulary crate. Its existing Cargo.lock already names the intended `semio-s-artifact-stdio-xlsx-base-rectangle-overlap` package with value and scratch-growth dependencies and lists that package under vocabulary.

Restored the manifest with the existing source as the library root and those exact dependencies. Vocabulary now depends on and explicitly re-exports that package as `rectangle_overlap`, retaining the existing consumer path and one implementation. The existing rectangle overlap integration law continues to target the vocabulary export. No source was moved and Cargo.lock was not edited.

The requested offline locked no-deps Cargo metadata failed before repair (20261226T171419358Z-887-63m4mk) and passed with the canonical package identity afterward (20261226T171647789Z-6941-qvzyjc). This does not compile the Rust law or resolve the full dependency graph. An attempted offline lock generation was cancelled before admission to avoid competing with the release; no lock generation was needed for the pre-existing package identity and dependencies.
