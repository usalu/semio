# Mesh model duplicate audit — 2026-12-04

Hub frozen cut bfe1352de7c4 reported duplicate fields module and PolygonMeshSource retirement implementation. Live 🧰️framework/🔨️modules/🏗️mesh-engine/📋️model/🦀️.rs SHA-256 675aeb6579f78959fa9a11acb1ec6aaa5a678236d289cf864e09cf708bc417e6 has one fields declaration at line 12 and one PolygonMeshSource retirement macro at line 263, grouped with the other mesh retirement owners.

The referenced 🧬️fields/🦀️.rs SHA-256 a8f06efba375c027d6f6943c71e9d79445806a3fb91101a89e17579a6b54c7c5 declares the three channel DslField owners once and imports native decoding from the value facade. The current model Cargo.toml SHA-256 d2ce927a88e26031be14619e7b55362f600938a8d37f156af54f5799a7a1a22c retains semio-framework-value and has no direct native-owned dependency. No owner edits or build were made; source inspection establishes only that these duplicated definitions no longer exist, not that the whole live crate compiles.
