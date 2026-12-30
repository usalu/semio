# Mesh target scale consumers

The inline target's authored coordinates are transformed by the shared anchored scale helper for the spatial problem, export volume and extent, viewer bounds, and drawn cage edges. Import initializes a source ID from authored positions and indices and identity scale. SQLite native preflight includes the source ID. Invalid transforms fail explicitly at the problem and export boundaries. Linked child meshes remain unchanged.

A language-neutral translated tetrahedron fixture in `🔨️modules/🧮️problem/🧪️tests/🧫️fixtures/mesh-scale.json` expects scaled vertices, bounds `[1, 2, 3]` to `[5, 11, 5]`, and volume 12. `mesh-scale-three.cjs` independently checked those numbers with installed three.js through `repo tools exec --light node`: passed. Rust tests were added for problem, export, bounds and edge projection, including a rejected invalid transform. They have not run here. A light rustfmt parse attempt remained queued for machine capacity and was cancelled; the root agent coordinates native verification.

Native compilation and integration remain pending. The new `Nest3dProblemError::InvalidMesh` requires the session's refusal diagnostic to handle the variant. The schema owner and root agent are implementing the schema, mutation and editor portions concurrently.
