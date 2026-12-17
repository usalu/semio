# 🧭 ws25: browser matrix rows for the mesh controls (2026-12-14)

New rows for the v3 FEM browser matrix, in `GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/rows-mesh-controls.mjs`. Registered in `matrix-v3/run.mjs` by one import and one spread (`...meshControlChecks(app)`) next to the core, model and results rows. Rows run for both 2D and 3D except where noted. Syntax checked with `node --check` only; nothing was run.

## Rows

| Id | Area | Dim | What it drives and asserts |
|---|---|---|---|
| `mesh.panel-open` | mesh | 2, 3 | Mesh tab opens; Mesh Settings, Singularities, Adaptive Refinement, Local Mesh Sizes, Mesh Quality shown |
| `mesh.order` | mesh | 2, 3 | Element Order > Quadratic reads back; quality readout shows elements (3D slow); restored to Linear |
| `mesh.global-size` | mesh | 2, 3 | Global Mesh Size 0.8 reads back; empty commit clears to Automatic |
| `mesh.range-error` | mesh | 2, 3 | Global Mesh Size 0 shows "Outside the allowed range"; cleared again |
| `mesh.singularity-mode` | mesh | 2, 3 | Singularity Handling > Detect reads back; restored to Refine |
| `mesh.point-loads` | mesh | 2, 3 | Refine at Point Loads switch flips off and back on |
| `mesh.local-size-add` | mesh | 2, 3 | Add Node Size adds a Remove row; Remove removes it |
| `mesh.quality` | mesh | 2, 3 | Smallest Angle, Largest Aspect Ratio, Edge Length Range, Angle Distribution shown; Elements > 0 |
| `mesh.adaptive-history` | mesh | 2, 3 | Adaptive Enabled, Target Error 1 %, Iterations 2: Adaptive Passes shows Pass 1/2 and a stop reason (slow, 600 s limit) |
| `solver.default` | results | 2, 3 | Solver reads Direct; Residual Limit and Eigenvalue Tolerance shown; iterative rows hidden |
| `solver.iterative-rows` | results | 2, 3 | Iterative shows Solver Tolerance, Solver Iteration Limit, Preconditioner; Direct hides them |
| `solver.eigen` | results | 2, 3 | Eigenvalue Tolerance 0.00001 reads back; default 0.000001 restored |
| `solver.formulation` | results | 2 only | Formulation > Plane Strain reads back; restored to Plane Stress |
| `contour.error-estimate` | results | 2, 3 | Contour > Error estimate reads back, results settle, image changes; default restored |
| `lang-mesh.de` | language | 2, 3 | Deutsch: Netzeinstellungen, Elementordnung, Globale Netzweite, Adaptive Verfeinerung, Löser-Einstellungen shown; English mesh labels gone; English restored after |
| `lang-mesh.en` | language | 2, 3 | Deutsch then English round trip: English mesh labels back, German gone |

Every row sets `interactiveMs: 1500` on its own (no change to `budgets.mjs`). Invariant ids are empty (`{ 2: [], 3: [] }`) because no invariant catalogue entry exists for these controls yet. Rows that change state restore the default in `after`.

## Labels and ids (confirmed in source)

- Labels: the 85 mesh labels in `✏️s/🔌️plugins/🏗️fem/⚙️engine/🖥️app-surface/🕸️mesh-panel/🗣️labels/🦀️.rs` (en and de) and the terminology entries `contour_scalar` ("Contour") and `contour_error_estimate` ("Error estimate" / "Fehlerschätzung") in both editor terminology files.
- Mesh panel root `fem2d-play-mesh` and `fem3d-play-mesh`, tab `fem{2,3}d.panel.mesh` labelled "Mesh" / "Netz".
- Numeric ranges and defaults checked against `🔢️spec/🦀️.rs` (global size open at 0, target error 0 to 100, residual and eigen tolerances open at 0, iterations at least 1).
- Solver rows `fem{2,3}d-play-results.solver|tolerance|…` and contour select `fem{2,3}d-play-results.contour-scalar`.

## Not confirmed (check on first live run)

1. How the Mesh panel is opened. The code only says group `Settings`. The row tries a tab or button named Mesh / Netz, then falls back to the Settings side panel. If neither is the real entry, `openMesh` fails every mesh row with "Mesh panel tab not reachable".
2. Toggle role. "Enabled" and "Refine at Point Loads" are built with `ui::toggle`. The rows accept a switch or a checkbox for "Enabled" but require a switch for point loads.
3. Whether the Contour list offers "Error estimate" before any adaptive or mounted report exists. The row fails with the option list if it does not.
4. Adaptive history text. The row expects the text "Pass 1/2" and a stop reason from the fixed list. A 3D cold run may take minutes.
5. The `Remove` and `Add Node Size` button names (English and German) are taken from the label table, not from a live page.
6. Quadratic 3D meshing is slow; `mesh.order` is marked slow for 3D only.

## Not done

- No row runs in a browser and none was added for the viewer apps.
- No row for the 3D Tet10 deformed view, the ZZ error history in 3D cold mode beyond `mesh.adaptive-history`, or the mounted 3D adaptive loop (not in the browser yet).
- `rows-mesh-controls.mjs` was edited on disk by someone else while this session ran; I used the current content as-is and changed nothing in it after that.
