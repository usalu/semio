# Backbone ordinary replay recovery

The live backbone declares `replay-ordinary.rs`, which was absent when the native cut failed. The authorized fleet mesh read on g1-m18 supplied the authored owner, test and JSON fixture. Their SHA-256 values are respectively `2175bb9b8d0369a92f11f41722b9a8af709299b0114c6c48d21d012fd898c814`, `34899f654614b037aac2b6c3c7e00542767315867f5ca0718695e9826d054f24`, and `4e3e3aadbd86b6807a39be55ac58cecf846f565d466a27f590c94c1ecb21c9b4`. Each was digest-checked and exclusively created at the declared backbone paths.

Independent Python SQLite wiring check `20261229T121901371Z-4485-5ryu23` passed: all eight fixture IDs are unique, exactly one expects ready, declarations connect owner, test and fixture, and the atomic transport reexports both referenced inbox symbols. This is not a Rust typecheck or behavioral test; the native retry must verify the captured source. No compilation was run here.
