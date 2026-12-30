# Placed sparse preview

Quality colouring rebuilt the sparse point layer from reconstruction coordinates while the normal layer applied scene placement. This displaced the coloured cloud from the mesh, camera poses and framing bounds. The recolouring path now applies the same placement before thinning and encoding. A JSON-backed regression checks translation and scale, preserved encoded positions and the replacement colours.

The focused `repo test-rust` run did not reach the test: Cargo rejected the upstream stdio image-export manifest because the `pdf` feature refers to an undeclared optional dependency. The `svg` feature has the same missing declaration and both are still used by feature-gated source. Adding the corresponding optional workspace dependencies is the smallest manifest repair, subject to the concurrent stdio refactor. The repo runner also refreshed the Remodel Cargo.lock during its setup. No test pass is claimed.
