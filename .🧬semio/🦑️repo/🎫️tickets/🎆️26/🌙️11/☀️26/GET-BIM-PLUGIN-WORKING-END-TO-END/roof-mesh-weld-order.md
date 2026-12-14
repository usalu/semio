# Roof Mesh Weld Order

Exact house-bcf-bay-roof-boundary-layer-planes inventory 1843071eb7fdd56884eecca80e35f77c76cd803525ad2f09ae7e667b02fbd658 was inspected without a build. mesh_where iterates source triangles and groups in order, subtracts storey elevation from z, and push_triangle discards cross-length at most 1e-18 while appending the remaining corners in order. IFC4 tessellation calls TriMesh::welded, emitting positions on first occurrence and one-based remapped face order, filtering faces whose remapped IDs repeat.

The key is [(x/1e-9).round() as i64, (y/1e-9).round() as i64, (z/1e-9).round() as i64] with Rust float-cast semantics, after the z shift. BTreeMap ordering does not order output; insertion encounter does. crease_normals first unwelds in existing triangle/corner order and modifies normals only; mesh_where ignores normals.

PagedMap has insertion order but uses UTF-8 keys. A sound initial paid implementation can use PagedList of quantized keys and first indices with a retained one-entry-per-turn scan; preserve original first coordinate and retire the index under original custody. A numeric indexed map may improve complexity but needs its own paid lookup and ownership proof.
