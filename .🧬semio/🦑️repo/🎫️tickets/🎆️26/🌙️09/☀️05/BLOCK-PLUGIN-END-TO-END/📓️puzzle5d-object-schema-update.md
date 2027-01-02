# Puzzle5D projection of the shared Puzzle3D representation field

The shared `Puzzle3dObject` now has `representation_id`. Puzzle5D planner projection carries its selected ID only when there is no nonblank explicit mesh override and exactly one matching catalog kind contains exactly one matching representation with a nonblank URL. Default catalog selection, unknown or ambiguous IDs, missing meshes and explicit overrides have no asserted ID. The planner still carries the resolved mesh URL. Brush suggestions do not supply a proven selected ID, and flatten inference consumes pose rather than representation identity, so those two projections use `None`.

Changed source: `✏️editor/🧠️precompute/🦀️.rs`, `🧬️schema/💡️inferences/🎛️flat-position/🦀️.rs`, and `✏️editor/🧠️precompute/🧪️tests/🔬️unit/🦀️.rs` under Puzzle5D standard 1 / subset any. The native regression uses the existing neutral catalog fixture and additionally checks duplicate representation and kind identities.

An independent Ajv-backed model checked eight fixture cases and both ambiguity cases (run `20270101T155913234Z-34223-ptzzpk`); tree-sitter parsed the three Rust files (run `20270101T155913234Z-34224-yqrq9v`). Neither check executes or typechecks Rust. Native tests remain unrun: managed capacity reported guard, -1676 MB headroom and 13 waiting requests.
