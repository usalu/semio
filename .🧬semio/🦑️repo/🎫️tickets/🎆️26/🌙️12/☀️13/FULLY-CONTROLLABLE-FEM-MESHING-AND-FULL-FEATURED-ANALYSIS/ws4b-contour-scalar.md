# Workstream 4b: user-selectable contour scalar (2D and 3D)

Selected scalar is part of the results-window config (per-window persisted view state), schema-first.

## Design
- `ContourScalar` (vonMises, principal1, principal2, principal3, maxShear, principalAngle) is a shared schema in `FEM/⚙️engine/🖥️app-surface/🧬️schema/🎨️contour-scalar` (json, graphql, proto, ts, rs). It maps to `semio_s_fem_analyses::StressScalar` and carries the legend unit (Pa, degrees for the angle).
- `Fem2dResultsWindowConfig` / `Fem3dResultsWindowConfig` gain required `contourScalar` (plus patch, diff, inverse, exchange and sparse `addressed_fields`).
- Editor command: the existing `setResultDisplay` accepts `{field: "contourScalar", value: <key>}` (a window-config command, undo-neutral like the other display fields).
- Results panel: new select row `fem{2,3}d-play-results.contour-scalar` in the Display section; en/de labels `contour_*` in both terminologies.
- Viewer: 2D `static_layers` uses `fem2d_nodal_scalar` and a legend that names the scalar and its unit; 3D non-mounted static path caches all six nodal fields per case and colours solids by the selected one, and names it in the caption.
- Engine bridges: `fem2d_nodal_scalar`, `fem3d_nodal_scalar_of` (the von Mises functions delegate).

## Known gap
The 3D mounted live session (staged job `step_recover_stress_element`, `Fem3dResultRequest` wire key) still recovers von Mises only; making it scalar-aware needs the scalar in the retained request identity (session area, owned by the mesh-wiring workstream). The 2D mounted path never drew contours. ZZ error (`zz_error`) is not offered as a contour (per-element, triangles only).

## Files
See the list in the final report of the agent (kept in sync below).
