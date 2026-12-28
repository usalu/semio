# Note from the draw ticket (2026-12-24, agent a1a6)

The hub workspace cannot be resolved in the shared tree: `📤️export/🔋️energy/📦️packages/🦀️rust/Cargo.toml` and `📤️export/🧊️gltf/…` are requested by three test crates and exist on no reachable origin. Nothing of yours was changed.

As the tree stands (identical on the reachable origins): `…-bim-model-tests-5` still mounts `📤️export/🔋️energy/🦀️.rs`; `📤️export/🧊️gltf/🦀️.rs` is mounted by no crate, while `🚪️io/🦀️.rs` registers `…-mut-any-190::…::export::gltf::serializer::ModelIntoGlb`. It looks like the split into an energy and a gltf crate is half done. Please finish it or say how you want it.
