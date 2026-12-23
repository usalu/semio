# Interaction richness: energy, reinforced concrete and FEM tools (agent energy-structure)

All values are design guidance, not certified calculation. No standard is applied in full.

## Common behaviour
- Keys follow the table "Keys" of the contract: `u` back, `x` cancel, `f` finish, `[` `]` fewer and more, `s` section or size preset, `r` rotate or flip, `Tab` next form. Entry modes: `p` points, `w` wire or curve, `a` surface (area).
- Each tool starts in its first pick state. `set.*` only assigns a value; `f` or Enter advances.
- Preview and commit use the same `parts` definition (`construct.parts`, windows `construct.hosted`). No tool delegates to `surface.construct` any more.
- A setting is a definition with its default; no state copies defaults into the context. Settings are kept while the tool is open, also after going back to the first state.
- Expressions that repeat are named definitions. Definition names were written by hand. The files were first produced and later restructured with temporary scripts that have been deleted; the JSON is the source.

## Tools, states, live values

| Tool (shortcut) | States | Live values |
|---|---|---|
| Hull (h) | footprint_first, footprint_opposite, axis_first, axis_end, axis_width, footprint_pick, massing | storeys, storey height, height, footprint, gross floor area, envelope area, heated volume, compactness A/V, axis rotation, facade azimuth |
| External wall (e) | baseline_first, baseline_second, baseline_curve, baseline_face, wall_height, wall_fabric | length, height, gross and opaque area, facade azimuth, U-value with tone, H_T, peak loss |
| Roof (r) | eave_first, eave_opposite, eave_pick, roof_form (form and pitch), roof_fabric | plan and roof area, pitch, ridge rise, slope azimuth, U-value, H_T |
| Base plate (b) | plate_first, plate_opposite, plate_face, plate_ground | area, thickness, exposed perimeter, B', U-value, H_T |
| Windows (w) | host_pick, span_end, opening_layout | offset, width, height, sill, count, spacing, window and wall area, window-to-wall ratio with tone, U, g, g*A, H_T, facade azimuth |
| RC column (rc) | column_axis, column_curve, column_face, column_section, column_height, column_reinforcement | section, height, slenderness, volume, self-weight, reinforcement ratio, steel area and mass |
| RC internal wall (ri) | wall_start, wall_end, wall_curve, wall_face, wall_section, wall_height, wall_bars | length, thickness, height, H/t, volume, self-weight, ratio, steel per metre, mass |
| RC external wall (re) | outer_start, outer_end, outer_pick, outer_envelope (height, then build-up and bars) | facade area and azimuth, core, insulation, cover, U, H_T, volume, self-weight, steel |
| RC one-way slab (o) | slab_corner, slab_opposite, slab_pick, slab_span (direction, support), slab_depth, slab_bars | span arrow, strips, side ratio, l/d with tone, design load, strip moment, volume, self-weight, steel |
| FEM line (l) | node_first, node_second, node_curve, line_mesh, line_section, line_supports | length, elements, element length, nodes, degrees of freedom, slenderness, node markers, supports |
| FEM surface (s) | surface_first, surface_second, surface_face, surface_mesh (wall height, then u, v, thickness) | divisions, element count and sizes, aspect ratio with tone, nodes, degrees of freedom, thickness, edge support |
| FEM solid (s) | solid_first, solid_second, solid_face, solid_height, solid_divisions | divisions x/y/z, element and node counts, degrees of freedom, aspect ratio, volume, base support |

In `outer_envelope` and `surface_mesh` (wall) the first `f` accepts the height (the flag `heightAccepted`), the second commits; `u` reopens the height. In `surface_mesh`, `Tab` switches the edited mesh direction. A pitched roof is one or two sloped parts (`rise`).

## Formulas and assumed constants
- H_T = U * A (no thermal bridges, no temperature correction factor). Peak loss = H_T * 30 K.
- Azimuth: +Y is north, clockwise. Sectors of 90 degrees.
- Hull: GFA = footprint * storeys; envelope = 2 * footprint + perimeter * height; volume from outer dimensions.
- Base plate: B' = A / (0.5 * P). Ground reduction after EN ISO 13370, simplified: wall 0.3 m, ground conductivity 2 W/(mK), d_t = 0.3 + 2 / U_floor; for d_t < B' U = 4 / (pi B' + d_t) * ln(pi B' / d_t + 1), else U = 2 / (0.457 B' + d_t). No edge insulation. ln y is computed as 8 (r - 1/r) with r = y^(1/16) (four square roots; within 0.3 % for y up to 10).
- Roof: area = plan / cos(pitch). Pitch 3 to 70 degrees. Pitched roofs are sloped parts (mono 1, gable 2). A gable names both directions (north and south, or east and west).
- Windows: window-to-wall ratio = window area / wall area (warning > 0.6, neutral > 0.4); solar aperture g * F * A with frame factor F = 0.7.
- Concrete: self-weight 25 kN/m3; steel 7850 kg/m3; steel mass = ratio * volume * 7850.
- Column: sides at least 0.2 m, ratio 0.2 to 4 %; slenderness = height * sqrt 12 / smaller side (pinned ends). Bands agreed with placeColumn: good to 25, neutral to 70, warning to 140, error above (guidance; about 25 is where EC2 5.8.3.1 usually lets second-order effects be neglected, 70 and 140 are practical limits).
- External RC wall: U = 1 / (0.17 + t / 2.3 + d / 0.035).
- Slab: strips = ceil(width across the span); d = h - 35 mm; l/d limit = 20 * K (K simple 1.0, end span 1.3, interior 1.5, cantilever 0.4); load = 1.35 * (25 h + 1.5) + 1.5 * 2.0 kN/m2. Governing moment q l^2 / n: simple 8; end span taken as propped cantilever 8; interior span taken as fixed at both ends 12; cantilever 2. The support label in the viewport states the system and formula.
- Reinforcement figures are the main (walls: vertical) bars only: no distribution bars, links or laps.
- FEM: line nodes = n * order + 1, 6 degrees of freedom per node; surface Q4 (nu+1)(nv+1), Q8 adds mid-edge nodes, 6 per node; solid Hex8 / Hex20, 3 per node; at most 256 elements (line 64).

## Picks
- Straight edges and two-point wires are used exactly (`start`, `end`); a line element keeps both heights.
- A rectangular outline or face is accepted only when its exact area fills its bounding box (0.1 %); wall faces must run along X or Y. A refused pick leaves the tool in the pick state and shows the reason at the object. Accepting turned outlines needs the outline points (contract request).
- Line elements are sheared `rise` prisms up to 75.5 degrees from level, stepped boxes above (contract request: free prism).

## Pointer axis
States that drag a height or a thickness declare `pointerAxis`: column_height, both wall_height states, wall_section, outer_envelope, slab_depth, massing, axis_width, roof_form, solid_height, surface_mesh. Vertical drags are signed, so a pointer below the base keeps the last value. column_section drags two plan distances at once and keeps the ground point. The simulator accepts the field.

## Attribute definitions
76 new definitions; `uValue` and `gValue` are numbers with unit and range. Schema `🗿️artifacts/📐️cad/🏷️attribute-spec`, check `check-attribute-definitions.mjs <module folders>`: 78 read, 106 committed keys, 401 simulated values, 0 problems.

## Removed
34 `From2PointsAndHeight`, `FromCurveAndHeight` and `FromSurface` action assets (capability stubs) with their typology, extension, TypeScript and test references, and the construct-kit mode concept. The TypeScript runtime no longer replaces `operation.action` by a mode action (it threw "Unknown constructMode" for these 12 tools). Rust engine branches remain (core-rust, after release).

## Verification
- Event scripts `interaction-scripts/energy-structure-*.json` (runner `energy-structure-run.sh`): full, cancel and invalid runs per tool, plus pick, refusal and inclined runs.
- `simulate-interaction.py --check` on all assets: 63 pass, 0 errors, 0 warnings; figure table 168 cases, 466 figures.
- `interaction-formula-review.py`: its 2026-12-22 expectations differ for my tools where behaviour was changed by decision (base plate ground reduction, window frame factor, gable row names, interior span q l^2 / 12) no other difference in my tools.
- Python oracle `commit-geometry` passes. Ajv: 63 valid.
- Not run: any TypeScript or Rust test or typecheck, the time-travel browser witness, any UI.

Test files to run (under `✏️s/🔌️plugins/📐️cad` unless noted):
- `⚙️engine/🏗️construction/🧪️tests/🔬️unit/🏘️aec-building-oracle/🟦️.test.ts`
- `…/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🔬️unit/🦀️.rs` and `🧾️commits/🦀️.rs`
- `…/✏️editor/⚙️engine/🧬️typology/🧪️tests/🔬️unit/🦀️.rs`
- `🗿️artifacts/📐️cad/🎬️interaction-spec/🧪️tests/🔬️unit/🦀️.rs`
- registries suite `…/✏️editor/⚙️engine/🗿️artifact/🧪️tests/🧪️core-interactions`
- `🧪️tests/⏪️time-travel`
- spatial-kernel tests under `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel`, TypeScript typecheck of the spatial-kernel and CAD packages

## Size and cost

Budget 81920 bytes of compact JSON. No live value was removed. The labels, prompts and warnings shortened for the earlier 61440 budget are written out again, and the slab has its own span step again. Other merged states stay (curve and surface picks, roof form and pitch, windows, RC wall build-up and bars, surface mesh): their prompts already change with the step. Some definitions used once were inlined for the old budget and stay inline.

| Tool | Compact bytes | Spare | Definitions |
|---|---|---|---|
| Hull | 62466 | 19454 | 57 |
| External wall | 62794 | 19126 | 64 |
| Roof | 62847 | 19073 | 66 |
| Base plate | 46623 | 35297 | 43 |
| Windows | 57364 | 24556 | 82 |
| RC column | 47946 | 33974 | 36 |
| RC internal wall | 57230 | 24690 | 57 |
| RC external wall | 63351 | 18569 | 76 |
| RC slab | 63261 | 18659 | 71 |
| FEM line | 61066 | 20854 | 60 |
| FEM surface | 61052 | 20868 | 76 |
| FEM solid | 57810 | 24110 | 59 |

## Not verified or simplified
- The window preview does not follow the pointer before the click on the wall.
- Windows have no curve or surface entry path (a window needs a host wall).
- Formulas are design guidance; none were validated against a certified tool.

## Prompts per mode and existing openings (2026-12-22)

- Prompts: conditional prompts carry `when`, the last one has none. Split by mode: curve or surface pick (hull, roof, slab, outer wall; `pickMode` remembers the key), roof form (flat, monopitch, gable), windows entry (single click, span), surface element (plate or wall; u or v division), solid element (x, y or z division), and height versus layup on the outer wall and surface element.
- Windows and existing openings: `clearOfOpenings` tests every new window with `overlaps` against `host.openings` (touching is allowed). A clash shows the `existing-opening` error label, turns the preview to `error` and fails the `valid` guard, so `f` does nothing until the windows are clear.
- Window-to-wall ratio = (new window area + existing opening area) / (wall length x height). Existing openings include doors: the record does not say what an opening is. Heat loss, solar aperture and window area count the new windows only.
- Figure rows: eight `constructWindows` rows in `oracle.py` (refused, committed, ratio). Event script: `interaction-scripts/energy-structure-windows-occupied.json` (scene object `wall-holed`).

## Column section shapes (2026-12-22)

- `column_section`: `s` steps square, rectangular, round; `p` steps the size presets (was `s`); `r` turns a rectangular section only. Default is square (0.3 m), matching `placeColumn`'s planned `context.section`.
- Typed: `set.width` (side or width), `set.depth` (switches to rectangular), `set.diameter` (switches to round). The stepper offers width or diameter by shape (`scalarEntry.when`).
- Round: area `pi*d*d/4`, volume `area*h`, slenderness `4*h/d`; rectangular and square `h*sqrt(12)/smaller side`. Steel ratio, area and mass follow the section area. The tool draws no bars.
- Round part: `shape: "cylinder"` with `extent [d,d,h]`; boxes send `shape: null`. New committed attribute `sectionShape` with its definition `🔲️sectionshape.json` and a catalog row.
- Six figure rows in `oracle.py`; event script `energy-structure-column-round.json`.
