# Planar preview projection

The previous canvas derived sheet copies and fit from committed placements, which omitted a candidate on an additional stock copy. Adding copies within their stock group shifts later committed sheets; recomputing fit can move all screen coordinates during an active gesture.

The canvas now appends candidate-only stock to the committed sheet order. Painting, pointer conversion and drop share the projection. Commands read the retained tool run and hold sheet identities and fit from press or drag-over through release, leave or cancellation. Picking and pinning use the committed outlines.

`planar-preview-projection.json` is a language-neutral two-stock case; `planar-preview-oracle.mjs` independently checks its positions, pointer inverse and target sheet using d3-polygon. The oracle passed with Node. The files were prepared outside production compilation inputs while the focused release compile ran.

The transient facet now carries the frozen sheet identities and fit, and a separate `SetProjection` mutation preserves the gesture mutation's shape. Its fixture covers applying and inverting projection state. The independent Python fixture oracle passed 4/4 cases, and `projection-mutation-oracle.mjs` passed its Ajv validation and overwrite/inverse checks. The nightly Rust parser accepted the transient module; typechecking was not run while release capacity was occupied.

The repository scene oracle now includes the same two-stock case. Eight Bun checks passed, and the edited Rust modules passed parsing. The exact Rust scene and editor tests are pending a complete compile.
