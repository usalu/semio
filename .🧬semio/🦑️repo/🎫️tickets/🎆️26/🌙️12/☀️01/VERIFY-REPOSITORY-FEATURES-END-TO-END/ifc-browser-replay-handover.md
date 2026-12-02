# IFC Browser Replay Handover

Read-only follow-up on 2026-12-01. No browser proof, service mutation, build, guest execution, or test run was performed.

## Current route and provenance

The existing Play development port 6033 refused a loopback HTTP request. The prototype runtime directories for stdio-ifc-4x3 and bim, and the Play union activation receipt at `🏢️semio-tech/🎡️play/dist/♻️activation/prototype`, were absent on this host. The stdio BIM descriptor remained 357,914 bytes with the 2026-11-26 10:38:51 UTC modification time recorded in the earlier audit. No producer receipt or current host observation establishes that it incorporates the December 1 example. These are bounded checks, not an inventory of every possible artifact or service. The shared S host on 6073 was not touched.

## Geometry-specific acceptance gap

The 4.3 demo at `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/📚️examples/🎬️demo/🏗️.ifc` declares IFC4X3_ADD2 and a single IfcWall, with a 4 by 0.2 metre rectangular profile extruded 3 metres. Its viewer source requests a mesh window and a separate inspector, and delegates mesh generation to the IFC4 geometry implementation. Thus the authored expected world-space bounds are x = [-2, 2], y = [-0.1, 0.1], z = [0, 3] metres; this source inspection is not an independently executed tessellation.

The generated Play boot case calls paintWitness and accepts any painted window; only generation3d is constrained to a 3D window. Consequently a populated IFC inspector can satisfy the gate even if the mesh window is empty. The world witness requires retained meshes or instances but, outside generation3d, does not require the canvas's matching draw revision or a nonzero vertex count. Its screenshot pixel census alone cannot prove geometry because window overlays can contribute pixels. The role-round-trip is a useful access path but, without a mesh-specific assertion after switching to viewer, it does not prove that the viewer drew the wall.

A meaningful follow-up should retain the independent IfcOpenShell tessellation results with fixture digest, compare actual retained mesh coordinates and extents to that reference with a declared tolerance, require a current matching canvas draw receipt and nonzero vertices, and assert the same after switching to viewer. Derive selectors from an actual mounted IFC surface before changing the gate. The fixture's source bounds must not be presented as a browser result.

The acceptance gate now requires the IFC 4.3 pane to report 3D paint, a current matching canvas revision and an IFC mesh whose identifier matches the canvas receipt. The retained mesh must have valid triangle indices and the independently established wall bounds. The ordinary boot and role round-trip both use this check. The fixture pins the authored IFC digest. An IfcOpenShell 0.8.4.post1 rerun tessellated one IFC4X3_ADD2 wall into eight vertices and twelve triangles with the expected world-coordinate bounds. The Play helper suite passed all 18 tests, including six IFC cases for inspector-only state, stale draws, no vertices, the wrong mesh, a unit placeholder, and the expected wall. Node accepted the updated acceptance file. This is gate and oracle evidence; the real browser replay remains open.

Playwright collection through Play's installed package CLI found exactly one filtered Chromium test, `semio-tech play › boots IFC 4.3 (stdio-ifc-4x3)`. The generic tool-led Playwright entry initially loaded a different test-runner instance and found no tests. Collection through the project-owned CLI loaded the gate successfully and launched no browser.

## Blocker and next action

The only registered gate containing the IFC case remains the full preparation chain; it is not safe to start as an unmanaged heavy task. The preceding component publication exhausted the memory guard and produced no descriptor, and a narrow 4.3 scoped gate has not been registered. A managed current component publication and corresponding lane/union receipts, or a separately identified private host with evidence tying its component bytes to current source, is needed before the browser replay. The geometry-specific gate should be tested against a known empty mesh/healthy inspector as a negative case as well as the independently tessellated wall as a positive case. No source was changed in this follow-up because the runtime surface and draw receipt could not be observed or verified.
