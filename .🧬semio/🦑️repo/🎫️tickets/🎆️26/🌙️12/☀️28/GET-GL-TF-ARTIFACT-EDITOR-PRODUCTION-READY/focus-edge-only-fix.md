# Selection and automatic fit of edge geometry

Selection bounds now process both face positions and authored edge positions under each instance transform. The vertex budget includes both lanes; the large-scene path computes and reuses a local box for each nonempty lane. Automatic fit retains both lanes when mesh data has arrived instead of reducing a mixed mesh to the face positions.

The neutral `mesh-lanes.json` cases cover face-only, edge-only, mixed, and mixed over the vertex budget, with translation, rotation, and scale. The test compares selection and automatic fit to independent Three.js Box3 and Matrix4 point transforms. Before the fix the edge-only, mixed, and boxed mixed cases failed; afterward the focused view-fit suite passed 11 tests and 90 assertions (run `20270101T050551232Z-74968-pjigbj`). The targeted typecheck was requested and remains pending. No native build was run.
