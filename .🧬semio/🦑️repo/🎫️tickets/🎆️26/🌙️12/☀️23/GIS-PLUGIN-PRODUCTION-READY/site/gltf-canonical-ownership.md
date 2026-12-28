# glTF morph target canonical ownership

The held GIS release run `20261228T162105213Z-70400-22b2k0` reported E0119 for `GltfMorphTarget`: the `CanonicalJsonTree` derive in `snapshot/🌳️scene-graph/🦀️.rs:125` conflicted with the handwritten `Tree` implementation in `snapshot/🌱️value/🧵️canonical/🦀️.rs:363`.

The live source already removes the derive and its `canonical_json(owner = semio_framework_pack_json)` attribute. The handwritten implementation remains and delegates node, child and key access to `OrderedAttributes`, preserving the object-shaped morph target representation. This is a concurrent repair; no source changes were made here.

Existing regression `🚪️io/🧵️json-source/🧪️tests/🧬️morph.rs` compares empty and populated targets with the language-neutral `🧬️morph.json` fixture and independent serde JSON, and checks canonical object shape and borrowed keys. No test or build was run here to avoid duplicating the active pipeline; a fresh build of live source is needed to verify compilation.
