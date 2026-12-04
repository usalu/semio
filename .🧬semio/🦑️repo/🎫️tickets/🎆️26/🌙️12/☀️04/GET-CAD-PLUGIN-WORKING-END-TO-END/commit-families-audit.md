# CAD Commit Families Audit (2026-12-04)

## Finding

The "17 `Unsupported` commit families" listed in the 2026-09-15 status are stale. The native interaction crate
`semio-s-artifact-cad-cad-interaction`
(`✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction`) already
implements every family natively (Nov 2026 work in `〰️curves`, `🔀️solids`, `🌀️surfaces`, `📏️measures`,
`🧲️scene`, `🧱️results`).

`grep Unsupported` in CAD Rust sources finds no producer: only the label `step_unsupported`
(`✏️editor/🗣️terminology/🦀️.rs:59`) and the edit-mode step-text parser (`✏️editor/🎭️modes/✏️edit/🦀️.rs:451`),
both display plumbing for a status string the commit runner no longer emits. `commit_session` ends in
`CommitOutcome::Rejected("unknown commit action ...")` only for actions no asset declares.

## Families, assets and native implementation

| Family (`commit.operation`) | Assets | Native implementation |
| --- | --- | --- |
| `solid.boolean{Union,Intersection,Difference}` (`command.finish`) | 3 | `🔀️solids::boolean` over Brep kernel booleans |
| `edit.split`, `edit.trim` | 2 | `solids::cutting_planes`, `solids::cut_targets`, `curves::split_wires`, `curves::trim_wires` |
| `edit.fillet`, `edit.chamfer` | 2 | `curves::corner_wire` |
| `edit.join`, `edit.explode` | 2 | `curves::join_wires`, `curves::explode_wires`, `solids::explode_solids` |
| `surface.loft`, `surface.sweep1`, `surface.sweep2`, `surface.networkSrf`, `surface.extrudeCrv` | 5 | `🌀️surfaces::{loft,sweep1,sweep2,network,extrude_curves}` |
| `feature.offsetSurface`, `feature.extrudeWire` | 2 | `surfaces::offset_surfaces`, `surfaces::extrude_wire_to_solid` |
| `measure.area`, `measure.distance` | 2 | `📏️measures::{face_area,vertex_distance}` -> `CommitOutcome::Measured` |
| `entity.createAnchor` | 1 | `measures::create_anchor` |
| `curve.construct`, `surface.construct` (delegating callers) | 2 | `CommitOutcome::Delegated` via `interaction.call` frames (`return_from_call`, `commit_run`) |
| primitives, curves, placements, transforms | remaining | unchanged, see `commit_session` |

Other previously open items are present too: `interaction.call` mode choosers (`CadCallFrame`, `return_from_call`),
`command.assignExtrusionDistance` (`run_named_action_effect`), `kernel.query` (`face.resolveIds`, the only query any
asset uses: 2 occurrences).

## Verification

- Language-agnostic fixture `🧪️tests/🧫️fixtures/🧾️interaction-commits/🔣️.json`: 68 cases covering all 60 catalog
  interactions (outcomes: 36 objects, 25 replace, 3 delegated, 2 measured, 2 copy, 2 scale, 1 move, 1 rotate; none
  rejected). The test asserts `covered == catalog` so a 61st asset without a case fails.
- Independent stdlib oracle `🧪️tests/🌐️languages/🧮️commit-geometry/🐍️.py` computes the expected numbers.
- Rust driver `🧪️tests/🧾️commits/🦀️.rs` drives each case through `start_session`/`apply_event`/`inject_selection`/
  `commit_run` and measures persisted topology through a fresh kernel (kernel volume vs tessellated soup cross-check).

## Residual (not commit families)

`box.snapSquareFootprint`, `box.rubberSquareFromCenter`, `box.rubberCornerFromCenter`, `box.setCubeHeightFromFootprint`
(`📦️box.json` advanced cube/center sub-modes) are still no-op named actions in `run_named_action_effect`; the default
point and diagonal modes commit.

## Result
