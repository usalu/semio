# Analytic solid GLB linework

Shooting’s browser renderer reads a bounded version 2 topology attachment from a GLB at the normal model-load entry. It validates the indexed topology, oriented trim-loop connectivity, shell ownership, finite geometry, right-handed frames and curve-to-vertex agreement before projecting lines, circles and ellipses from their analytic trims. The attachment uses GLB model coordinates and shares the mesh placement and camera. The existing version 1 edge attachment is still supported for edge-only content. The new path uses the tessellation for surface visibility and keeps the browser’s general B-rep cutter guard. Native exact geometry certification and Boolean custody are separate from this projection.

## Verification

- Managed renderer run `20261230T052907251Z-42435-xfblzt` passed 165 tests and 15,897 assertions. The neutral exact cube projects identically to an independently reconstructed edge representation and rejects stale curve references and displaced endpoints. The exact cylinder exercises full circular edge trims, a cylindrical seam and perspective projection. Three.js independently agrees with its trim evaluations.
- Chromium’s real WebGL preview and SVG path accept the full solid GLB. The PNG alpha samples confirm the center is opaque and the background transparent. The earlier cube regression failed before version 2 support was connected.
- The independent Node/Ajv topology test accepts the neutral cube and cylinder and rejects malformed graphs, oversized bytes and a reflected frame.
- The current web release preflight resolved the runtime imports of 104 pinned inputs, and the two release gating laws passed. The added full-application `shot-brep` journey bundles successfully and will check File Import, SVG export and reload against the fresh Pages package. It has not been run against the installed package, which contains the previous renderer.

## Native and release state

The native decoder reads the planar line-based subset into an explicitly uncertified body. The native cutter’s funded source cursor and native assembly’s segmented page authority have been added to the shared source tree. Exact-head Rust compile and test verification, native import routing, model allocation custody and native Booleans remain open. The scoped Hub lock refresh `20261230T053021532Z-46721-rpnqjz` is queued for memory; the Hub lock does not yet include the new existing first-party parser dependency for the representation crate. The renderer edges lock entry already includes the funded cursor dependencies.

The fresh browser-core run `20261230T052451939Z-94749-cqepgc` captured its outer source graph and is live at the managed capacity gate. The earlier renderer-only staging run `20261230T043046780Z-43597-g50uct` is also still live, with no candidate receipt. The installed Pages receipt remains `a463829170d3f5abfbf79b988a19f95ba59782db5b606796949e0a9d6114a673`. No commit or push was made.
