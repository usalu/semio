# IFC Degenerate Mesh Witness

The Play IFC browser witness previously accepted a mesh with all eight expected bounding-box corners but twelve collapsed triangles, because it checked only index validity and triangle count. A neutral acceptance fixture reproduces that false positive. Before the fix its focused Bun test failed with expected `false` and actual `true`.

The witness now requires at least the fixture's twelve triangles to have nonzero area, computed from the cross product of their vertex edges. The focused current-source suite passed all 19 cases through `repo tools exec --light bun -- test ./🏢️semio-tech/🎡️play/🧪️tests/🧪️playvisiblecontent/🟦️.ts`, including the existing valid wall and the new collapsed mesh. This prevents the demonstrated false positive; it does not prove a closed wall, unique faces, or a successful browser replay.

The existing independent IfcOpenShell audit could not be rerun in this invocation: the current `repo` Python environment has no `ifcopenshell` module. The prior recorded third-party tessellation evidence remains separate from this change. No native build or browser was started.

## Closed Surface Follow-up

Three additional neutral cases exposed the remaining false positives before the follow-up: repeated nonzero triangles, a missing face replaced by a duplicate, and an inward diagonal all passed. The current witness identifies coincident vertices within the fixture tolerance, requires nonzero triangles on the six expected bounding planes, checks each face's area, requires each geometric edge exactly twice in opposing directions, and requires one connected mesh. It accepts both independently indexed triangle seams and a globally reversed winding, while rejecting one flipped triangle. This makes the witness specific to the fixture's rectangular wall; a mesh with unmatched T-junctions is rejected even if it would otherwise cover the same surface.

The focused Bun suite passed 25/25 current-source tests. The ticket-local `ifc-wall-surface-oracle.py` independently calculated geometry with Python standard-library operations and agreed on the surface cases, including split indices; it evaluates surface geometry only and deliberately does not evaluate draw-revision metadata. This is not a third-party library. The earlier IfcOpenShell result is the independent tessellation reference, but was not rerun here. No actual IFC browser replay has been established and no browser or native build was started for this follow-up.

The repository fleet declined the Windows test-file request before dispatch because its worker observations were incomplete. The local Bun result remains the available focused execution evidence. Windows execution and a real browser draw remain open.
