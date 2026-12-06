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

## Box sub-mode helpers (implemented 2026-12-04)

`box.snapSquareFootprint` (cube from a point-mode corner), `box.rubberSquareFromCenter` and `box.rubberCornerFromCenter`
(center mode, square or rectangle), `box.setCubeHeightFromFootprint` (squares the footprint, `height` = side) now write
`context.origin`/`corner`/`height` in `run_named_action_effect` (`interaction/🦀️.rs`) and as registry actions in the TS
engine (`🎬️actions/🏃️action-execution/🟦️.ts`, `boxFootprintPatch`). `commit_primitive_box` now places the box at the
componentwise minimum corner, so a footprint dragged toward negative axes commits where it was drawn.
Fixture: six new `primitive.box` cases (cube from a point corner positive/negative, cube from diagonal, center
rectangle positive/negative, cube from center) computed by `box_cases()` in the stdlib oracle; fixture now 74 cases.

## Oriented and vertical-first boxes (implemented 2026-12-05)

Schema-first decision: `CadObject` already carries `origin` + `extent` + `orientation` (beams and bars use it), so no new
shape was needed. `📦️box.json` gained one commit param, `yaw` (`context.yaw`, absent = 0), and
`commit_primitive_box` commits an oriented box as `origin` (the footprint corner the frame rotates about) + local
`extent` + a Z-axis quaternion; without `yaw` it still commits at the componentwise minimum corner.

The remaining seven helpers are native in Rust (`run_named_action_effect`) and TS (`boxFootprintPatch`, exported with
`BOX_FOOTPRINT_ACTION_IDS`):
- `box.tripletRubber` / `box.tripletCommit`: frame = first edge `p0 -> p1` (`yaw`), width = signed distance of the pointer
  from the edge; `origin` shifts to the low side, `corner` is the opposite footprint corner in that local frame (so
  `hasValidBox` holds at every yaw), `previewA`/`previewB` the world bounds of the rotated footprint.
- `box.initPeakAboveOrigin` (peak 0.25 above the origin), `box.peakFromOriginZ` (peak at the pointer's z),
  `box.verticalRubberCorner`, `box.verticalFinalizeFootprint` (base footprint at origin z, `height` = |peak - origin z|,
  origin lowered when the peak is below).
- `box.cornerFromLengthWidth`: `corner = origin + (length, width)` from the `set.footprint` payload `{ length, width }`
  (or `value: [length, width]`).

Fixtures: 8 further `primitive.box` cases (`oriented_box_cases()`: three-point left/right of the edge with `yaw`, vertical
up/down, typed length/width positive/negative; geometry via complex numbers). The Rust driver gained a `payload` step key
and a `yaw` object expectation (quaternion check). Fixture: 82 cases, 61 interactions; oracle `--check` clean.

TS: `🎬️actions/🧪️tests/📦️box-footprint-helpers/🟦️.test.ts` (7 tests, all 11 helpers incl. registry presence and a run
through `executeActionCapability`) passes with `vitest run --config <ticket>/vitest.cad.config.ts`; native
`tsc -p <ticket>/tsconfig.cad.json` reports 0 errors. Rust (fixture driver, `commit_primitive_box`) is unverified by cargo
here by instruction; the Rust agent's consolidated run covers it.

## Orientation across TS, kernels and previews (2026-12-05)

- TS commit: `runCreateBox` passes the `yaw` commit param to the kernel; `SpatialKernel.createBoxFromCorners(Diff)` and
  `boxModelDiff` take an optional `yaw`. `boxModelDiff` rotates the eight vertices about the minimum corner and, for a
  rotated box, omits the axis-aligned persisted `box` primitive (the shell topology then rebuilds the solid). Owned kernel
  (`🧠️semio`): `boxHandle` = `box`, `rotate` about Z, `translate`; the face-normal map is rotated by yaw. brepjs
  facade (`wasm-engine`): `rotate(box, yaw deg, { axis: Z, at: minimum corner })`; the worker wrapper forwards the input.
  `boxHandle` is re-exported from the package entry `@semio-tech/s-spatial-kernel-ts/semio`.
- Previews: `box-preview` display items take an optional `yaw` expression (schema: TS `DisplayItemSpec`, Rust
  `DisplayItemSpec::BoxPreview.yaw`; `📦️box.json` sets it from `context.yaw` on all 11 box-preview items, and the
  three-point width state now previews `origin`/`corner` instead of `previewA`/`previewB`, which were dropped). Rust
  `display_item_to_json` emits `yaw` when non-null. Renderers rotate about the minimum corner: CAD renderer
  (`BoxPreviewItem`, `computeBoxPreviewLayout(..., yaw)` returns `{ position, scale, yaw }`), framework scene record
  (`WorldEngagementPreviewRecord.yaw`), wgpu overlay (`append_oriented_box_wireframe_lines`) and `World3dHost` (TSX +
  scene schema).
- Tests (native vitest `🎬️actions/🧪️tests/📦️box-footprint-helpers/📐️oriented-box.test.ts`, 6 tests; helper tests, 7): the
  vertices of every oriented box in the oracle fixture (`yaw` cases) equal the corners the test derives from the
  fixture's `origin`/`extent`/`yaw`; the action runtime path with the `yaw` param yields the same vertices; the preview
  layout center/scale/yaw match; `boxHandle` issues `box`, `rotate`, `translate`. Native `tsc -p <ticket>/tsconfig.cad.json`: 0 errors.
  Not run: brepjs OCCT facade rotate (wasm engine, differential-oracle only) and the Rust/wgpu pieces (no cargo).

## Fixture regeneration (2026-12-05)

Recorded rows were rebuilt from the current fixture file (not the earlier scratch copy) and the oracle rewritten:
82 cases before and after, no case dropped or changed (`measure.volume`, `edit.*`, linked-editing-era cases intact);
`--check` clean. Two assets on disk have no case: `building.mushroomcolumn.placeMushroomColumn` and
`building.wall.placeConcreteWall` (model definition `aec.building.concrete`, added by another agent). It is not in the
Rust catalog's `RAW_INTERACTION_ASSETS` yet, so the Rust coverage test (`covered == catalog`) still holds at 61; whoever
registers the catalog must add their two recorded cases.

## Residual

None among the box helpers: all 11 `box.*` helper actions are implemented.

## Result

`repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-cad-cad-interaction` (2026-12-04): 24 passed,
0 failed, including `every_interaction_commits_the_result_its_fixture_declares` (68 fixture cases, 60/60 assets, no
`Rejected`) and `every_model_definition_interaction_drives_to_a_commit_outcome`. No code change was needed: the
native runtime already commits every family, so DONE holds as found. The September status "Open" line is obsolete.

Box helper update: the interaction-crate run for the four box helpers was not completed here (cargo queued behind other
runs, then stopped on the coordinator's request; the Rust agent's consolidated CAD test run owns verification). The
stdlib oracle `python3 🐍️.py --check` passes on the regenerated 74-case fixture.

## Concrete building definition (`aec.building.concrete`)

- The structure catalog already embeds the definition: typologies `building.wall` and `building.mushroomcolumn`, interactions `placeConcreteWall` and `placeMushroomColumn` (catalog now 63 interactions; unit test and unique-keys oracle count bumped to 63).
- Rust: the concrete wall commit is a bar centered on the segment (thickness 0.2, height 2.7) and oriented along it, matching TS `constructLinearPrism`; origin is `p1 + thickness/2 * (dy, -dx)/span`, orientation a Z-yaw quaternion. The unit test now expects origin `[0, -0.1, 0]` for the axis-aligned wall.
- Mushroom column: extent `[0.5, 0.5, 2.7]` at the first point. Its interaction key was changed from `w` to `m` to resolve a unique-keys defect.
- Oracle: `concrete_cases()` in the commit-geometry python oracle adds 4 cases (2 per interaction); fixture is now 86 cases / 63 interactions, `--check` clean.
- TS: new `constructColumn` (cylinder, radius 0.25, height 2.7) exported from the kernel package; the structure extension registers `building.wall.placeConcreteWallFrom2PointsAndHeight` on `core.constructLinearPrism` and the mushroom command on `core.constructColumn`.
- TS tests: `construction/🧪️tests/🔬️unit/🟦️.ts` reads the interaction-commits fixture and checks the wall ring corners and the column cylinder against the oracle values (25 tests pass); native `tsc -p tsconfig.cad.json` reports 0 errors.
- Caveats: the Rust changes since the last green cargo run are listed under the Rust verification list below and are not verified by cargo; the Rust agent owns the consolidated run. (The column and window mismatches noted here earlier are closed in the next section.)

## TS and Rust parity for every `aec.building*` two-point interaction

Decision per typology JSON and interaction assets (the assets are authoritative):
- Columns (`building.building.column`, `structure.structure.reinforcedconcretecolumn`, mushroom column): cylinders of radius 0.25 on the first point. Rust already did this; TS now registers `core.constructColumn` for the building and structure columns instead of a box.
- Windows (`building.building.window`, `energy.energy.windows`; primitive kind `surface`, a glazed pane along the two points): a 0.05 thick bar centered on the segment and oriented along it. Rust was wrong: its window branch matched the string `windows`, which only the energy typology contains, and it used an unoriented box. Rust now matches `window` and orients it like walls. TS registers the new `core.linearPrismOfThickness(0.05)`.
- Walls (0.2, centered, oriented): unchanged on both sides.
- Beams and railings: the assets pass `p0`/`p1` and no height, so Rust treats them as line members (origin at the first point, section `0.3 x 0.3` / `0.05 x 1.0`, oriented). TS had registered `constructLinearPrism`, which needs `pointA` and would refuse; it now registers the new `core.barOfSection(across, up)` that builds the same frame.
- Every other typology: the axis-aligned box of the two points. Rust used the first point as origin; it now uses the minimum corner like TS (and like the oracle).
- Minimum dimensions: no asset or typology JSON declares one (grep over every `aec.building*` definition), so one rule now holds in both engines: no clamp; the exact span is used; a plan side of exactly zero becomes 0.2 (TS `constructBoxFromPoints` already did this, Rust now does via `plan_side`); a zero-length wall or window refuses (TS throws, Rust returns no object). The Rust 0.5 clamp is removed and the oracle (`plan_side`, `placement`, `concrete_cases`) follows the same rule.
- Oracle: `building_cases()` and `placement()` in the commit-geometry python oracle add 22 cases (11 `place*` and 11 `construct*` interactions, four point pairs each: a normal one, a reversed one, a span below 0.5 (0.36 diagonal) and one with a zero plan side). Fixture is 152 cases / 63 interactions, `--check` clean, no interaction dropped.
- TS: new `construction/🧪️tests/🔬️unit/🏘️aec-building-oracle/🟦️.test.ts` bootstraps the registered extensions, runs the registered command of each of the 24 `aec.building*` place/construct interactions (including the two concrete ones) on both point pairs and compares the recorded cylinder, prism corners or box corners with the fixture origin, extent and yaw, the same fixture the Rust driver asserts. the 24 interactions x 4 pairs pass (97 tests); the four extension suites (7 tests) and the construction suite pass; `tsc -p tsconfig.cad.json` reports 0 errors.

## Rust files changed in this whole session (for the Rust agent to verify)

All paths under `/Users/ueli/Documents/semio`; `ENG` = `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine`.
- `ENG/🕹️interaction/🦀️.rs`: box helper arms, removal of the 0.5 clamp (`plan_side`, zero-span refusal), oriented box commit (yaw), box-preview yaw display, wall frame, window/column/bar/box rules in `commit_from_2_points_and_height` (min-corner origin for plain boxes).
- `ENG/🕹️interaction/🧪️tests/🔬️unit/🦀️.rs`: catalog count 63, wall origin expectation.
- `ENG/🕹️interaction/🧪️tests/🧾️commits/🦀️.rs`: driver step `payload`, `yaw` expectation.
- `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🦀️.rs`: `BoxPreview.yaw`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🗃️model/🧬️scene-records/🦀️.rs`: preview `yaw` field.
- `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🌉️bridge/🖌️overlays-and-gumball/🦀️.rs`: oriented wireframe overlay.
Suggested gate: `repo cargo --store=shared --configuration=prototype -- test -p <interaction crate>` (plus the framework world crates for the last two files). Fixture and asset edits the Rust tests read: `ENG/🕹️interaction/🧪️tests/🧫️fixtures/🧾️interaction-commits/🔣️.json` (regenerated by the oracle), `…/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/📦️box.json`, `…/🧱️aec.building.concrete/🕹️interactions/🍄️placeMushroomColumn.json` (key `m`).

## Repo-route fixes (`repo test-file`)

- `runCreateBox` (`ENG/🎬️actions/🏃️action-execution/🟦️.ts`) now omits `yaw` from the box input when it is 0, so the axis-aligned contract (`{cornerA, cornerB, height}`) the kernel stubs and the loading suite expect is unchanged; only oriented boxes carry `yaw`.
- `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🎚️config/🟦️.ts` (owner of `@semio-tech/cad-js`): `server.fs.allow` now also lists the directory of the resolved `brepjs-opencascade` entry (the repo route stages a checkout whose `node_modules` links into the shared `.cache` store), because the renderer suite imports `brepjs_single.wasm?url` from a package store outside the checkout when run by the repo route.
