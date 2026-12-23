# Rust test compile errors (schema and command tests, from ws-check-15)

Nothing compiled or run here; names and signatures were checked against source.

| Test | Error | Fix |
|---|---|---|
| paged-transform | E0716, closure temporary | control built inline in the `from_snapshot` call |
| apply-filter, transform-image, fill-region, fill-selection | E0282, generic builder | `RasterMutation` annotation |
| create-layer, reorder-layers | `RasterDiff.artifact` is gone | assert schema, id, title, assets, pixels are all unwritten |
| resize-layer | no `find_layer_mut` | `iter_mut().find` by `layer_node_id` (canvas is a root layer) |
| change-layer-transform, patch-layer unit | `retire_cold` on `RasterDiff` | import `MutationDiff` |
| ungroup-layer | `Mutation` has no `diff` | `ColdMutation::diff` |
| select-pixels companion, arrange-layers | `diff`/`inverse` not in scope | import `ColdMutation` |
| command-tests Cargo.toml | pixel-edit needs import ingress | dev-dependency `semio-s-artifact-raster-raster-import-ingress` |

Untested: borrow checking of the touched crates runs only after type checking passes; `Cargo.lock` of the raster workspace gains one dev-dependency edge.
