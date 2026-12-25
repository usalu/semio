# 🧬️ Conflicts, part `schema` (2026-12-23)

Scope: conflicted and `both` files under `✳️any/🧬️schema/`, `✳️any/🧪️tests/`, `✳️any/🔮️oracles/` (sqlite excluded) in `~/.frz/features1223-r1`. No conflict marker remains there. Nothing was compiled.

## Resolution
- Both additions kept everywhere, 1223e entries first (underlays before the feature entries); 1223e numbers unchanged.
- `🧪️tests/🧬️schema` unit `Cargo.toml` was already resolved by the Cargo part.
- Oracle catalogue: merged structurally (by id); 274 vectors = 267 feature + 7 underlay. Rust variants, kebab list, mutation JSON schema, test list and both feature tables agree on 274.
- Roofs: feature roof forms (barrel, butterfly, gambrel, per edge) ported to 1223e's multi-part eaves (`form_surface`; a part with holes falls back to flat with `SkeletonFailed`); form ridge lines and shells kept.
- Model graph: 1223e moved `NodeKind`/`ModelNode` to `🕸️model-graph/🔑️nodes`; the feature `Terrain` kind was added there (38 kinds, after `Region`). The feature `session`/`instance` move out of the module stays.
- Compute: terrain and foundation `SolidEntry` got `stand_in: None`.
- `🧊️element-solids/🫧️stand-ins` (1223e file, not in the list): added `Foundation`, `Terrain`, `Pad` arms, which its exhaustive match lacked.

## Checks
Proto field numbers and names, GraphQL types, JSON keys: no duplicates. `rustfmt --check` (nightly) on the Rust files: no parse error. TypeScript files strip cleanly.

## Open
- `🧊️element-solids/🧪️tests/🔷️outlines/🦀️.rs`: `after` and `displace` match `SolidFamily` exhaustively and lack `Foundation`, `Terrain`, `Pad`, so the test will not compile. It needs a fixture sample per family, and a decision on what a bodiless terrain or pad reports.
- `solid_value` returns early for terrain, so a terrain without a mesh gets no stand-in.
- The `ModelMutation` union in `🧬️mutations/🟦️.ts` and `🔗️.graphql` lacks the 11 workset and design-option mutations; base, feature and 1223e lack them too.
