# 🔍️ Independent review of the new geometry and tool code (2026-12-24)

Nothing was compiled and no Rust or TypeScript ran. Everything about Rust behaviour is by reading. Names as in `brief.md`; `E` = `ANY/✏️editor/⚙️engine/🕹️interaction`.

## Fixed

| Defect | Effect | Fix | Test |
|---|---|---|---|
| `kit::keep_foreign_property_sets` carried the whole `cad.attributes` set, `shape` included, over to a reshaped element that wrote no attributes of its own (shell, offset, draft, fillet, mirror). Only the merge branch filtered `shape`. | A shelled or filleted cone or tube kept its parameter rows; editing one rebuilt the plain primitive and threw the edit away. `tools.md` says the record is dropped. | `shape` is removed from the carried set; an emptied set is not carried. | `ANY/✏️editor/🧪️tests/🔬️unit/🧱️hosted-openings`, one more block in `reshaping_an_element_keeps_…` |
| `solid_tools::own_faces` measured an open profile with 64 chords per piece against an absolute 3 mm. | Revolving a large open arc (half circle above about 10 m radius; chord sag 6 mm at 20 m, computed) rejects the swept face: "empty shape" or missing faces. | Chords double until the sag is under 0.5 mm (at most 4096). | fixture case "revolve a wide arc into a dome" (radius 20 m); harness, `🐍️oracle.py`, `🔮️opencascade.mjs` know scene `arcs` |

Run: `🐍️oracle.py --write` then check, 40 cases agree; `🔮️opencascade.mjs`, 33 of 33 measured cases agree. The driver `a61a4575d9650d7e2` was told about the changed tests.

## Open, larger (read, not run)

1. **Polar and grid arrays drop domain attributes.** `transform.copy` goes through `copy_entry`, which keeps the element's `cad.attributes`; `surface_tools::grid_array` and `transforms::rotate_selection` with `keepOriginal` create objects that carry openings only. Arrayed cones and tubes lose their parameter rows, other recorded attributes are lost. Fix: make both arrays yield copies through the same entry as `transform.copy`.
2. **Offset of a cylinder or sphere.** `solid_tools::reshaped` does not move the origin for these typologies (axis convention), but the result has owned topology and `CommitScene::bounds` reads `origin .. origin + extent`. Selection bounds and extent snaps are then off by the radius (plus the distance). The same holds for parametric cylinders and spheres in `bounds()` today, so the fix belongs in `bounds()`: read the mesh, or know the axis convention.
3. **Bounds come from a 50 mm tessellation** (`results::shape_bounds`). Origin and extent of curved results can be short by up to the sag, which matters for small parts.
4. **Curve offset, arc meeting an arc non-tangentially where one radius equals the distance:** `Side::crossings` with the collapsed arc (a line of no length) divides by zero; the NaN piece is dropped by `trimmed`, so a neighbour arc can vanish without a refusal. No NaN reaches a commit. No fixture can express an arc chain yet.

## Checked, no defect found

- Preview reuse: the key holds the scene revision (with construction plane and hidden layers), tool, action and every evaluated parameter; a changed operand or revision drops the job; `forget` drops it on cancel and tool change.
- One action, one undo step: the commit emits one tool request; release after a committing press finds no `pointerPress` in the restarted session.
- Construction planes: tools run wholly in the plane frame and outcomes are mapped by `outcome_to_world`.
- Array copies share the source's topology child, as `transform.copy` does.
- Revolve input: the kernel refuses a profile crossing the axis and an axis outside its plane.
- `reshape_parameter` origin arithmetic under rotation and scale; ellipse, slot and ring construction; anchoring of bare faces and wires (`merge_representation` returns them).
- Blend: mitre corner, ellipse net and inward signs read through; not proven, they rest on the `solid-edges` table running.

Not reviewed in depth: blend job staging, pcurves, the variable and three-radii corners, the offset, shell and draft kernel operations themselves (only how the tools call them).

## Second round (items 1 to 4 above, then fixed tolerances)

Nothing compiled. Open items 1 to 4 of the first round are now fixed.

### Fixed

| Item | Change | Test |
|---|---|---|
| Arrays and kept mirrors drop `cad.attributes` | `Replacement::copies` (`Copied{id, source, reflected}`) from `array.grid`, `array.polar`, rotate and mirror with the original kept; `kit::carry_attributes` gives the copy its source's set. A reflected copy does not take `shape`. | hosted-openings unit test |
| Bounds after offsetting curved solids | `CommitScene::bounds` reads the owned topology exactly; without one, a cylinder is bounded about its axis and a sphere about its centre. Origins are unchanged. | `a_round_body_is_bounded_exactly_at_every_size`, fixture `exact` |
| 50 mm bounds | `results::shape_bounds` uses the kernel's existing tight bounds (`BrepSession::bounds_sync`): closed form for lines, conics, sphere, cylinder, cone, torus; refined sampling for spline curves; spline surfaces tessellated at 1/1000 of their size. | same test, 4 mm and 300 m rings |
| Curve offset drops pieces | Sharp offsets whose two neighbours never meet (an arc that shrinks to a point, or a line and a shrinking arc that stay apart) now turn about the joint, which is the exact offset. Before, a chord was added and trimmed away, or a NaN arc vanished. No refusal was needed. | "offset past a collapsing arc", "offset beyond the mitre of an arc"; scene `chains` |

### Fixed tolerances that now scale

| Where | Was | Now |
|---|---|---|
| Drawn meshes (`tessellate_geometry_handle`, `mesh_from_owned_brep`, primitive meshes, derive analytics, mesh and outline export) | 0.1 m deflection, 10 mm wires for owned breps | a fiftieth of the shape's size, at most the old value |
| `picked-edges` `DRAWN` (which edge or face was picked) | 1 mm | 1/1000 of the drawn size, at most 1 mm, floor for single precision far from the origin |
| `operands::flat` | 0.1 mm | same rule, at most 0.1 mm |
| Offset of a spline | 1 mm | 1/4000 of the spline, at most 1 mm |
| `own_faces` profile match, tessellation, chords | 3 mm, 0.5 mm | 1/500 of the profile; tessellation and chords a sixth of that |

### Listed, not changed

| Where | Value | Effect |
|---|---|---|
| `strip_degenerate_triangles` | area 1e-10 m² | drops real triangles below about 14 µm; keeps needle triangles far from the origin |
| `wires::plane_of`, `surface_tools::closed_loop` and `planar` | 10 µm planarity | fine for typed input; an imported curve on a large site may be called not coplanar |
| snap and annotation sizes (`DEFAULT_TOLERANCE` 0.25 m, `CELL`, `GRID_STEP`, `SNAP_LIMIT`, `PLAIN_PIXEL`, `ANCHOR_SIZE`, `STAND_OFF`, `HANDLE_REACH`, `CAD_DUPLICATE_OFFSET` 1 m) | metres | too large for millimetre parts where no pixel size arrives; they belong to a document unit or the view scale |
| `planar` hole prism | reaches 1 m | harmless, scales nothing in the result |
| `construct` `CLEARANCE`, `FLUSH`, `CORNER` | 10 mm, 1 µm, 1 µm | openings only; 10 mm overshoot is wrong for openings in millimetre hosts near another face of the same host |
| `JOINT` 1 µm, `solid_tools::SMALLEST` 1 µm | | fine for both scales |
| BREP kernel | `Resolution::DEFAULT.linear` 0.1 µm; absolute constants such as revolve `PLANE_TOL` 1 µm, blend `SHORTEST` 0.1 mm, `FLAT_EPS`, `CIRCULAR_TOL` 1e-3, `SLIVER_PROBE_TOL` 1e-2, `FLUSH_CLEARANCE` 0.05 | not examined site by site; the last four are the ones to check first |

### Run

- `🐍️oracle.py --write` then check: 42 cases agree.
- `🔮️opencascade.mjs`: 41 of 41 measured agree, including the six exact bounds. OpenCASCADE has no mitred offset of the notched arc beyond 1 m (it returns nothing), so its rounded offset is measured and the four convex corners replaced by sharp ones.
- A scratch Python copy of `raw_offset` and `trimmed` gives the same lengths as OpenCASCADE at 0.5 and 1.0 and the fixture's at 1.1 and 1.25, with no open ends. It is not the Rust.

### Risks for the test run

- Shapes under 5 m tessellate more finely than before; mesh tests with fixed counts may differ.
- The `exact` cases need the kernel to offset a cylinder and a sphere; that was not run.
