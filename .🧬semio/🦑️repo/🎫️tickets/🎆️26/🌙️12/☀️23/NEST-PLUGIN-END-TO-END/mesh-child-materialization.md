# Mesh child materialization

The shared Nest3d schema `resolve_mesh_child` resolves only the handle local owner and reports absent, wrong type, unsupported topology or invalid geometry. It preserves local coordinates, joins all primitives with checked index offsets, handles indexed and unindexed triangles, strips and fans, rejects nonfinite/degenerate geometry, and checks oriented edge closure and nonzero signed volume. This is a closed-boundary validation, not a proof against self-intersections or cancellation among separately oriented shells.

The spatial problem uses the same boundary for both parts and containers and carries the object id, kind and cause on failure. Mesh coordinates retain zero engine offset.

The language-neutral tetrahedron fixture exercises split primitives and nonzero origin; tests cover attached owners, absence, wrong type, open geometry, bad indices, unsupported topology, strips and fans. `mesh-child-three.cjs` independently checked the fixture using the installed three.js 0.182.0: bounds `[1, 2, 3]` to `[3, 5, 7]`, volume `4`, all triangle areas positive. Ran via `repo tools exec --light node` successfully.

Native tests were not run in this delegated task per the instruction to avoid a heavy native build. A light rustfmt check waited for constrained machine capacity and was cancelled. Rust test cases are authored but not yet executed.

`mesh-child-check.py` extracted the actual Rust boundary into a direct-rustc harness and passed absent/wrong owner, multi-primitive offsets, open mesh, invalid indices, line topology, triangle strip/fan, and a 1e12-coordinate translation. Signed-volume accumulation is centered on the first referenced vertex. This harness uses stand-in child and snapshot structs, so it does not replace full crate tests.

`ArtifactChild` cloning and its retained-clone cursor preserve the owner Arc, and a store test asserts pointer identity. The Nest host has no inspected path attaching a local owner; host/history materialization and retention have not been verified end to end.
