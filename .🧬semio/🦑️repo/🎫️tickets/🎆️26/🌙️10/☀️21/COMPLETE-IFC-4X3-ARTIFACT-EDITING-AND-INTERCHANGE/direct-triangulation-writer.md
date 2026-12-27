# Direct triangulation writer

Closed triangulations without authored normals now use a writer session created from the already captured IFC work. The session keeps one output backing across the original vertices, triangulation-normals, pn-indices, triangles and triangulation-validation phases and closes in a finally block. Authored-normal and open or unknown sets retain the original normal-transport path. Both paths share the source-domain checks and staged topology validation.

The session retains a private geometric identity topology for closed-solid validation, not a second output mesh. The direct iterator also closes its session on cancellation.

Verification through repo tools exec --light bun: tfs-writer, tfs-admission and gltf-normals passed 190 tests. These cover real extraction routing, preserved phase events, open output, authored normal vectors and corner indices, existing stage cancellation behavior, and closing an entered direct iterator without finishing. repo typecheck remained pending and was cancelled without a result.
