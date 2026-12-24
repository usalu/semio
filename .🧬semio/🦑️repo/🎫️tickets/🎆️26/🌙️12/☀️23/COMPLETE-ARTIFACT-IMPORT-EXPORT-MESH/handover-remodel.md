# Handover: remodel

Nothing changed in `✏️s/🔌️plugins/📸️remodel`; no edge added, nothing built or run.

Read-only notes (from source, unverified by a run), in `🚪️io/🦀️.rs` and `🚪️io/🧩️primitive-merge/🦀️.rs` of the remodeling subset:
- A `(from, into)` pair takes one row, so mesh and point cloud must share the one remodeling -> mesh edge (triangle primitives plus a `Points` mesh); import has to split them again, because `semio_mesh_to_mesh_data` appends `Points` positions to the mesh vertices.
- The `semio/mesh` hub holds triangles, lines and points only, and no transforms.
