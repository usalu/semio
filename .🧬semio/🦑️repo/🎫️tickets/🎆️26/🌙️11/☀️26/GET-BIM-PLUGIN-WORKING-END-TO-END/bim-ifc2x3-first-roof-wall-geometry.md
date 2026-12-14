# IFC2X3 First Roof Wall Geometry

The two ticket Family House captures are IFC4 and do not provide an IFC2X3 row-number oracle. The checked-in older House IFC2X3 fixture has seven swept wall bodies; its unrelated faceted bodies demonstrate the schema topology but do not establish this wall geometry.

The warm wall emitter chooses the attached-envelope mesh path before local placement and axis. Its IFC2X3 mesh writer welds first-occurrence vertices, resolves each through the writer point cache, emits one polyloop, outer bound and face for each triangle in source order, then emits a closed shell and faceted brep. Body and axis shapes, product, usage and deferred relationships follow. Shared point reuse means row numbers cannot be inferred by simple arithmetic.

OriginalUncutWallMesh verifies the source read, operation and wall scope, a complete cap and an empty authored opening inventory. Its paid counts, point_step and triangle_step give the original first-occurrence welded positions and zero-based faces. The staged IFC4 first-wall fixture reports 10 positions and 16 triangles; the equivalent IFC2X3 graph still needs its own paid spatial predecessor and graph-bound point cache and faceted row writer. The source-only donor is 🗑️generated/ifc2x3-wall-mesh-source.rs; it has not been typechecked or executed and does not append rows. The normal editor route remains gated.
