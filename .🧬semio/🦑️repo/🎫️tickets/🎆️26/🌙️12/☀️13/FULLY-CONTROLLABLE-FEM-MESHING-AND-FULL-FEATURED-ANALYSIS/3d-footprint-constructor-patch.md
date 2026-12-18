# Solid Construction and Clipboard Patch Chunks

These chunks are pending the atomic source wave. Fixed identity literals are scoped by the solid ID, so fixture solids may use the same local vertex strings. They are authoring input, never a runtime fallback.

## Fixed authored fixture literals

For a four-vertex no-hole fixture use the explicit field:

```rust
footprint_vertex_ids: vec![vec!["v-0000000000000001".into(), "v-0000000000000002".into(), "v-0000000000000003".into(), "v-0000000000000004".into()]],
```

For the three-vertex fixture omit the fourth literal. For the six-vertex L fixture append `v-0000000000000005` and `v-0000000000000006`. For a four-vertex outline and triangular opening add a second explicit ring with `v-0000000000000005`, `v-0000000000000006`, and `v-0000000000000007`. An update of an existing solid must clone its existing identity rings rather than supply the fixed birth literals. Every test that mutates fixture ring cardinality must edit the IDs explicitly in the same step, including undo expectations.

## Clipboard parse and paste

`📋️clipboard/🦀️.rs::parse_solid` must parse the required `footprintVertexIds` as nested arrays of strings and reject invalid shape, malformed IDs and duplicates across rings. Its existing `FemSolid { id, outline: moved(...), holes: ..., ..solid }` paste preserves those IDs under a freshly minted solid ID; the composite solid/vertex namespace therefore yields distinct authored targets without a coordinate or ordinal guess. Copy serialization must carry the IDs explicitly. Existing fixture/transport tests must check round-trip and distinct composite targets.

## Imported geometry and AddSolid

`🖥️play-app/🦀️.rs` creates a solid directly from imported `outline` and `holes`. This path needs the same staged original-operation mint as `🎮️commands/🧊️add-solid`; do not share the test literals or derive IDs from geometry. Both must hand an already complete identity-bearing solid to `CreateSolid`; allocation/partial owner and cancellation remain on the admitted original Work. The existing `IdentityBirthCursor` allows one vertex birth or one empty-opening transition per paid turn.

## Examples

The house factory currently accepts runtime `outline` and `holes`, so it cannot infer durable IDs from lengths. Extend its calls with explicit hand-authored identity rings per solid and preserve those same values in JSON and DSL. Demo and concrete-forest examples need the same corresponding explicit data. A helper that generates IDs from ring indices is not an acceptable production substitute.
