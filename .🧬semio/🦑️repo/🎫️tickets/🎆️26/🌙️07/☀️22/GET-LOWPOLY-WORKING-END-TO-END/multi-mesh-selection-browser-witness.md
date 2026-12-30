# Multi-mesh selection browser acceptance

`select-linked-across-meshes` seats two separate authored cubes through the file picker, frames both, and Shift-picks one face on each. It waits for the guest’s active object and active component to confirm each pick, runs the authored Select Linked keybinding and requires all six faces on the active cube with unchanged geometry. It then invokes Triangulate through the command palette. The browser must show twelve distinct topological face IDs on each of the two original mesh instances, and one undo must restore the six quads on both.

This edit is a witness for both per-object retained component sets. The selection DOM alone carries only the active object’s components. The transient host overlay can include qualified IDs for a previous pick, so the case uses resultant topology to prove that both object selections survived and expanded.

The shared picking helper can restrict candidate triangles to an exact instance while retaining occlusion tests against the entire scene. The release browser run remains pending.

The corrected authoritative witness was discovered in run `20261227T153300259Z-54407-6nyq98`.

The durable selection case now also checks the authored `componentSelectionIds` display lane. It requires the two selected face IDs after additive picking and the exact six IDs from each mesh after Select Linked. The independent topology edit and undo remain part of the witness.
