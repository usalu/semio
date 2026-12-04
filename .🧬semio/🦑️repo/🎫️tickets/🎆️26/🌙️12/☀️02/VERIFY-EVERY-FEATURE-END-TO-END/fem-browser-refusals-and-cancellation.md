# FEM browser refusals and pointer cancellation

Three independent Chromium sessions used the live retained React editors on 6248 and 6249. Both routes returned application/wasm for the FEM core, 178,454,807 bytes with SHA-256 e203de3cbb9ae6f7fef6d15a0870fc759e21091540d8709d76fa94bc2fcb1ccc. This identifies the live development component checked after the runs. All three matrix runners exited zero.

- FEM 2D opened Add Region through the Command surface with a mesh size of 1. The shell reported the capacity of 80 points and 40 triangles per region and recommended a mesh size of at least 1.422 for the given region. The region count stayed at one, with zero console errors.
- FEM 3D opened Add Solid through the Command surface with missing material ID c30. The notice named c30 and directed the user to add or select an existing material. The solid count stayed at its initial value, with zero console errors.
- FEM 2D pressed and moved a real gumball handle, delivered a synthetic browser pointercancel, then released the mouse. The ridge node remained selected with no fatal browser errors. This check measured selection survival. It did not measure geometric rollback.

Generated result files are in the ticket directories fem2d-mesh-limit, fem3d-invalid-material and fem2d-pointer-cancel.

A stronger follow-up used the actual SVG X-move handle inside Canvas2dHost. This corrected a full-screen pixel-diff probe that selected unrelated UI over a DIV. The browser confirmed mouse capture on the SVG circle and a live preview marker before delivering pointercancel to the real target. After cancellation the marker cleared, ridge remained selected, and both its exact coordinates [4, 7.6] and the solved caption held. A subsequent real drag and release on the same handle changed only X to 7.000000000000001, then the Demo solved again. The probe exited zero with no console errors or fatal errors. The independent stock Move matrix also passed. [Reload and persistence](fem-reload-persistence-boundary.md)
