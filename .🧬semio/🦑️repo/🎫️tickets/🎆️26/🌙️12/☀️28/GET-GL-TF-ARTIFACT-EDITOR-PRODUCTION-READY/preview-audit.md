# glTF preview audit

The editor uses the shared viewer surface at `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/👁️viewer/🧩️surface/`. It assembles mesh and image content, instances, camera, lighting rig, selection, gizmos and scene pages. View commands expose shading, lighting, tone mapping, grid, variants, camera presets and picture export.

- `🪟️viewport/🦀️.rs`: `document_stamp` hashes only the version, first 64 bytes of the first buffer and first accessor. Distinct documents can collide and reuse the wrong first-frame bounds. Use a genuine document identity scoped to the open document rather than a partial-content hash.
- `👓️view/🦀️.rs`: hidden and folded sets are keyed only by node count. Unrelated documents with the same node count inherit each other’s state; structural edits with equal counts also reuse stale indices. Scope to document identity and use stable node identity or explicit edit remapping.
- `👓️view/🦀️.rs`: `selection_bounds` uses accessor min/max only; geometry without bounds frames at its node origin. Frame-all includes hidden nodes. Reuse resolved geometry bounds and filter hidden descendants when framing.
- Tests are adjacent under `🪟️viewport/🧪️tests/🔬️unit/🦀️.rs` and `👓️view/🧪️tests/🔬️unit/🦀️.rs`. Add cases for equal-prefix documents, same-count documents, missing accessor bounds and hidden geometry; browser proof is needed for rendering and controls.
