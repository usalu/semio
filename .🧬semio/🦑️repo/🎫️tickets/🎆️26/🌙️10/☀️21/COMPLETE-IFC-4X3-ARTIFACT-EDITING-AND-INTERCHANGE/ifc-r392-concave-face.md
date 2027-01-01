# Exact trimming of concave IFC AdvancedFaces

This fixture replaces the split caps of the reentrant IFC L-prism with two single, explicitly concave cap faces. R391's proved reentrant shell candidate rejected the concave face loops in `20270101T075750344Z-24979-zjya8i`.

R392 checks exact oriented area and refuses touching or crossing nonadjacent boundaries before triangulation. It uses exact ear selection for a simple concave outer loop, keeps authored collinear vertices and triangle face associations, and checks the result with the closed-shell validator. The known positive shell has nine authored faces, 14 vertices, 24 triangles and volume 36. The fixture still has a single planar outer loop per face.

The initial native suite passed eight cases and 21 assertions in `20270101T075900028Z-41363-wfok9f`. Strict TypeScript passed in `20270101T075900027Z-41361-kj9l28`. The current one-file plan after the ear-probe work guard is `b5d77b7ca3d97d91b455dd4fe451c9511e0b7fea733c758cf1c9522a084a7345`. Independent IfcOpenShell verification and deterministic candidate builds are queued.

The refined native regression passed nine cases and 22 assertions. It includes a positive-area cap whose two nonadjacent edges cross. The candidate rejected that boundary before mesh admission. `20270101T080040337Z-71968-ys8bkp`.

The axis-aligned and oblique caps both preserve the enclosure. The expanded native run passed ten cases and 25 assertions in `20270101T080253035Z-11237-zcds6w`. The shear case recomputes authored frame normals for the transformed planes and preserves source volume.

IfcOpenShell 0.8.4 independently found zero IFC4X3_ADD2 EXPRESS violations, 14 authored vertices, 24 triangles and source volume 36. Receipt `20270101T075956167Z-58656-aqbtnz`. The matching builds emitted ten assets totaling 7,072,139 bytes. Manifest `8789f5b34c928babf22027585c8e6b1f0c5792f624cfd9c1d6849a276f3ca170`, build `20270101T075956166Z-58662-kps6o5`, authentication `20270101T080555459Z-61281-npkqsb`. Focused native, Chromium and WebKit qualification `20270101T080609778Z-61896-royaif`.

The full focused qualification passed 23 cases and 92 assertions in `20270101T080804212Z-73784-wmm75a`. The first run stopped before browser testing because the overlay loader matched an ordinary source it did not replace. The corrected loader binds only the planned files and passed all native and browser cases against the same candidate bytes. Chromium and WebKit each confirmed the concave notch in both previews and preserved the native IFC download.

Installed ordinary source reproduced the candidate. The owner staged the exact package and passed two physical Chromium cases and 14 assertions in `20270101T080944455Z-90537-gqbd6g`. Source receipt `896262c9774ab0e4ec38bc07ab24c0234b7ac52bd048d978fa49618e82b95280`, Pages receipt `be8b5fbaad69d2881e5993bc4541e07226a03fa1544ed73601b97a670f4c7f82`.
