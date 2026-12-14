# IFC wall mesh receiver boundary

The inspected writer is the `zgy-house-bcf-wall-source-and-exact-close` staged writer. The separate `zhd-wall-developed-ring` owner (manifest `0a2e0004c4cb06725d4e358ee71629809c8df53c57832b3bc803cff4ed6d0dc4`) exposes terminal source-checked `count` and funded indexed `row_step` for developed wall face pairs. It is not a triangle mesh: triangulation, world-coordinate extrusion, and warm-compatible welding have not yet been issued.

The ordinary IFC4 `ifc/🧊️brep/🦀️.rs::tessellation` runs `TriMesh::welded()`, returns no body for an empty index list, writes `IFCCARTESIANPOINTLIST3D`, and then `IFCTRIANGULATEDFACESET` with one-based welded triangle indices and the ordinary unset fields. IFC2X3 uses a separate brep path.

The lower writer already has an atomic typed-receipt pattern in `Ifc::receive_point_once_step`: the caller establishes issued graph and source, the method checks the payload and row reservation, pays for the receiver and append together, and writes the actual row ID in the same turn. This pattern can support the two mesh rows once an upper owner can prove the exact source-owned welded point/index sequences. It does not itself authenticate a caller-provided geometry payload.

A safe successor needs a terminal source-issued welded mesh owner, indexed funded reads tied to its source, wall ordinal and graph, an owned donor for nested point/triangle lists with paid backing and bounded per-element decimal preparation, and two typed commit receipts. The face-set commit must verify the point-list receipt belongs to the same writer and the one-based indices are the actual issued indices. Both empty mesh and cancellation must retire source and donors without emitting partial rows. The lower writer need not import the wall crate: the source-owning upper continuation performs these checks and privately drives the lower commit. A public raw-row API or implementable unsealed trait alone cannot establish that proof.

No receiver was staged: the necessary wall mesh witness does not yet exist, and a stand-alone unchecked receiver would not satisfy source authority. The current editor route is unchanged. No build was run.
