# shape-draw: drawing tools of spatial.shape

Tools: line, polyline, arc, circle, controlPointCurve, interpolateCurve, constructCurve, plane, constructSurface, loft, sweep1, sweep2, networkSrf, box, sphere, cylinder.

## State (2026-12-22)
Simulator `--check` 16 of 16 (0 errors, 0 warnings), schema validator 63 of 63, layout script clean. Scripts: `interaction-scripts/shape-draw-*.json` with `shape-draw-scene.json`. No `repo` test, typecheck or build was run for this round (freeze).

## Commits
| Tool | Commit |
|---|---|
| controlPointCurve | `curve.controlPoint` points, degree (1..5, default 3, lowered to points-1), closed |
| interpolateCurve | `curve.interpolate` points, closed |
| loft | `surface.loft` sections (`scene.wires` records), closed, ruled |
| sweep1, sweep2 | `surface.sweep1` rail, sections; `surface.sweep2` railA, railB, sections |
| networkSrf | `surface.network` curves: one `{id, edges:[id]}` record per picked curve |
| line | `curve.line`; `repeat` is the chain flag, `carry` chain, chainFrom, bothSides, angleSnap |
| others | unchanged |

## Behaviour notes
- Loft needs 2 sections (closed: 3), all closed or all open and unbranched. Open sections stay valid.
- A rail must be one connected, unbranched wire of any number of segments; one or more unbranched cross sections.
- Network takes four or more curves. Exactly four must form one closed loop; with more, the kernel judges the arrangement (crossings inside curves cannot be seen by `scene.wires`).
- Loft, sweeps and network highlight every picked curve and number picks with `markers`.
- Box `start` now clears origin, corner, height, yaw and diagA (a three-point `yaw` leaked into the next box).
- Box snaps footprint points; heights do not snap.
- Keys: `f`/Enter finishes; line and curve free lock is `k`; arc, circle and box cycle modes with `m`.

## Unverified
- Rust and TypeScript runtimes against these assets; nothing rendered or timed.
- `every_model_definition_interaction_drives_to_a_commit_outcome` now attaches real curves for loft, both sweeps and the network surface; edited, never compiled. The circle prompt and dangling-state tests were already current.
- `📚️examples/⚙️machine/🔣️.json`: nothing reads it by path (searched with `git grep`); not regenerated. `📚️examples/🔣️machine.json` is what the dev command writes.

## Test files to run after the freeze
- `✏️editor/⚙️engine/🕹️interaction/🧪️tests/🔬️unit/🦀️.rs` (includes commits, vocabulary, richness)
- `✏️editor/⚙️engine/🗿️artifact/🧪️tests/🧪️core-interactions/🎞️e2e/🟦️.ts`
- `✏️editor/⚙️engine/🎰️stately/🧪️tests/🧪️semio-tech-cad-js-stately/🟦️.ts`

## Formula-review fixes

| Finding | Fix | Figure-table case (hand-computed) |
|---|---|---|
| Arc annotation showed 90 for 270 degrees | `sweep` on the angle items (arc, line, polyline, both curves), same value as the readout row | arc and line at 270 degrees |
| Vertical outline showed 0 m2 | `polygonArea` in the outline's own plane; `polygonDefect` hides it with a reason label | triangle 3 x 4 = 6 m2; crossing outline has no area |
| Box height dragged to 2.5 committed 2.51 | removed the `+ 0.01` in `first_corner_height` | 4 x 3 x 2.5 = 30 m3 |
| Box and cylinder dragged or typed downward built upward | context flag `below`; preview, dimension and commit use the lowered base, height stays positive | box -2.5, cylinder -3; commit cases in the commit-geometry oracle and fixture |

Box snapping of the height point is unchanged. Vertical box mode already handled downward picks.
The schema and simulator accept `sweep` and `polygonDefect` (63 of 63 valid). Open: Rust and TypeScript (requested, not verified). Figure-table rows are edited in its `🐍️oracle.py`, then `--write`.

## Pointer axis

`pointerAxis` (vertical) is declared on box `first_corner_height` and `vertical_end` and on cylinder `end_of_cylinder`. The cylinder's height-from-horizontal-distance fallback is removed: the pointer is a point on the axis, and in plan view the height is typed.

## Curve preview

controlPointCurve and interpolateCurve preview the built curve: definition `curvePoints` (`bsplinePoints` / `interpolatedPoints`, count 256), polyline `curve` (role preview), readout row `curveLength` taken from the samples.
