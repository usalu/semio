# core-typescript: the second implementation of the interaction vocabulary

## Does the running CAD app use this TypeScript? No.
- The live editor is Rust: `✏️editor/🦀️.rs` drives `semio_s_artifact_cad_cad_interaction::{start_session, apply_event, can_commit, ...}` (`⚙️engine/🕹️interaction/*.rs`) and `render_body` returns a component tree. The app is the Rust wasm guest inside the framework React shell.
- No import of `@semio-tech/cad-js`, `@semio-tech/cad-cad-ts` or `✏️editor/⚙️engine/{📺️renderer,🗿️artifact,🏃️runtime,🎬️actions}` exists under `💻️os`, `🎡️play` or `🧺️demonstrator`.
- Consumers: in-source and dev tests, the Storybook story `✏️editor/📖️stories/🎭️renderer`, the four TypeScript extension packages `📐️cad/🧩️extensions/*/🟦️.ts`, the dev package `✏️s/🧑‍💻dev/📐️cad`.
- `📐️cad/📦️packages/🦀️rust/package.json` names `@semio-tech/cad-js` as a dependency; no import behind it was seen.

## Implemented
- Evaluator: new kinds, closed function set incl. `flatten`, null/false semantics, strict admission (`isExpr`), named `definitions` (earlier-only, on demand, once per environment object = one pass, no outer variables).
- Spec parser: strict effects, display items, guards, commit params, definitions.
- Effects `scene.snap`/`scene.host`: scene index (features, priority, scene-order ties, app grid 1 m), built once per model revision.
- Display: all new items, formatting by quantity (half-even on the exact binary value, en/de), tone as sign plus word, DOM live panel (`aria-live`, localized name).
- Commits `construct.parts`/`construct.hosted` as one undoable model change.
- Runtime: a `set.*` handler of the current state precedes the built-in length lock and `scalarEntry`.

## Choices where the contract is silent, and divergences
- `construct.hosted`: an empty or null `openings`/`parts` means none; a non-empty degenerate list is refused (the python oracle drops degenerate openings instead).
- Hosted parts without `typology` get the interaction's produced typology.
- The TypeScript scene index holds objects only, not loose model geometry.
- A model box carries no authored yaw, so a host read from a model has its axis direction normalised to (-90°, 90°].
- Renderer performance was not tuned (no user sees this renderer). Parts reuse one box geometry.

## Verification
See the final report of the agent for the test runs.

## Second vocabulary step

Done in TypeScript:

- V1 `rise` in the part reader, `boxPartCorners`, `construct.parts`/`construct.hosted` (sheared vertices) and `PartsItem`.
- V2 `when` on entry rows: `offeredEntryRows`; the first offered row takes a bare number. Callers in the runtime, the display resolution and the REPL pass the context.
- V3 `field`, V4 falsiness and equality by value (evaluator).
- V5 `runtime/📏️selection-records`: event targets carry point, length, area, volume, start, end, direction. A kernel without `faceArea`/`solidVolume` leaves area/volume off.
- V6 `scene.wires` (`interaction-state/〰️wires`).
- V7 keyed `command.addSelection` removed; `selectionBboxCenter` also writes into `points`.
- V8 `commit.repeat`/`carry` (a child session never repeats). V9 `commit.outputDataPath` removed; the parser refuses it.
- Transition-key rules (`brokenKeyStates`) in the strict parser.
- C1 to C6 `runtime/🎚️commit-params`: exact names, localized refusals, `transformPoint`. New actions `transform.mirror`, `curve.controlPoint`, `curve.interpolate`, `surface.loft`.

Refused by the TypeScript kernel (localized): `bothSides: true`, closed B-splines and closed interpolation, closed and ruled lofts.

Choices and limits:

- Sloped parts are not hosts of the scene index.
- `ids` parameters accept ids or selection records.
- `transform.copy` and `transform.move` action calls still constrain by `moveMode`; a runtime `transform.copy` commit refuses `moveMode` as a parameter, `transform.move` is not in the parameter table.

## Verification

Nothing is verified. No test executed and no type check ran: the runs of `🎬️actions/🟦️.ts` ended without running (exit 1 before vitest, then 75) and the last one was cancelled by the coordinator (130). Checked statically only: the parameter names of the shipped assets match the commit parameter table, no asset carries `commit.outputDataPath`.

## Third step (contract as of 2026-12-22 evening)

Done: `commit.repeat` as expression (`commitRepeats`), `markers`, `entity-highlight.entityId` as list, `angle.sweep`, `polygonArea` in the outline's own plane and `polygonDefect`, `scene.wires` expanding a picked segment to its whole curve (`sceneCurves`/`chainCurves`), `normal` on closed planar wire selection records, commits `surface.sweep1`/`sweep2`/`network`. The richness test now also plays the `🔢️figures` table through the runtime (new `setSceneGrid`).

Refused by the TypeScript kernel (localized): `surface.sweep2`, `surface.network`, `surface.sweep1` with several sections, lofts and sweeps through curved edges. A wire with a curved edge has no `length` (no exact arc length here).


Test risks: the figures rows were never run; the test kernel is the preview math with a stub command commit, so figures that need face area or solid volume of a picked body may show nothing.

## Fourth step: mitre, presentedBy, definition names, capable figure kernel

Nothing here has been run or typechecked.

- `mitre` = `[start, end]`: part reader, corners, exact volume (`boxPartVolume`), `construct.parts` solid, preview mesh (real geometry from the corners). A mitred object records `attributes.hostFrame` (local bounding length, thickness = depth), as the Rust scene index derives it, because a trapezoid does not give its thickness by itself.
- Hosted openings in a mitred host keep the slanted ends. Refused with a localized reason: an opening that crosses a slanted end, or one that would leave a pointed piece.
- `presentedBy`: read by the manifest parser. `presentedModelDefinitionIds` scopes typologies, interactions, actions, transformations and objects of a pane; the definition switcher lists only definitions without `presentedBy`. These changes are in `spatial-kernel/⚙️engine/📐️geometry/{📥️definition-catalog,🧭️definition-ownership}` and the catalog barrel, outside the original row.
- Definition names: longer than 28 characters, or numbering an existing bare or lower-numbered name, is a parse error.
- The figures test uses a `BrepjsKernel` (only the command commit is stubbed), so face areas and solid volumes are computed. Whether brepjs measures the preview-built yawed boxes (they carry no primitive record) is unverified.

## Pointer axis (nothing run or typechecked)

- React viewport (the one the browser test uses): `world3dEngagementPoint` in `World3dHost/🎯️marquee-and-bridges` serves press and move alike; `world3dAxisPointerV1` in `🧲️handle-drag` reuses `world3dHandleDragParameterV1`; scene schema knows the `pointer-axis` record.
- Shared vectors: `axisPointer` in `🧲️handle-drag.json` (computed with exact rationals), read by the TypeScript test `📺️renderer/.../🧪️tests/🧲️world-handle-drag` and the Rust handle-drag unit test.
- Second runtime: `pointerAxis` in the spec, `pointer-axis` display item, snap levelled onto the axis, a pointer with `point: []` is not applied and the prompt asks to type the value.
- These framework files are outside the original row.

## Preview revision, prompts per mode, common height, existing openings (nothing run or typechecked)

- Revision: the `pointer-axis` record carries `revision`; the React viewport sends it with `worldPointerMove` and `worldPointerDown` (0 without an axis). The TypeScript runtime ignores a pointer event whose `revision` differs; absent means unchecked. TypeScript derives the number from the axis, hosts only echo it.
- Prompts: `when` (guard name) on a `label` item in role `prompt`; the first such label without values that holds is the prompt. An unknown guard hides its prompt (fixture); `when` outside a prompt label is a parse error.
- Common height: `height` on the `parts` item and `construct.parts`.
- Openings: `attributes.openings` holds fractions of host length and height; `scene.host` returns them in metres; function `overlaps`; `construct.hosted` refuses an overlap.

## `sum` and the final Rust batch (nothing run or typechecked)

- `sum(list)`: numbers only, empty list 0, otherwise null.
- `overlaps` is null for a non-list or a row lacking a side (shared fixtures).
- `scene.host` always returns `openings`; authored box scenes and models both carry the recorded fractions.
- `construct.hosted` also refuses openings of one request that overlap each other.
- The richness test now reads `💬️prompts-and-revision`. It does not read `📐️mitred-parts` or `📏️selection-measures`.

## Free intervals, mitred parts, selection measures (nothing run or typechecked)

- `freeIntervals` and `nearestInterval` follow the contract. The shared expression fixtures held no cases for them yet at 18:15; the richness test carries the contract's cases.
- `construct.hosted` refuses any opening that reaches into a mitred end (the shared rule; before, only one crossing the slanted face).
- `📏️selection-measures`: the rows for polylines and boxes run. Rows with arc or spline pieces, plane and other surfaces, cylinders and spheres are reported as skipped: the TypeScript runtime measures none of them.

## Test run of 2026-12-22 (installed vitest, not `repo test-file`)

Runner: `cad-vitest-run.sh <file> <name> [config]`. Missing shared framework modules get empty stand-ins (`cad-vitest-missing-files.config.ts`), so results hold only for code that does not use them. The semio session wasm of 29 November was used as it is.

| File | Result |
| --- | --- |
| `E/🎬️actions/🟦️.ts` | 813 passed, 12 skipped (selection measures TypeScript does not measure) |
| `E/🗿️artifact/🟦️.ts` | 147 passed |
| commit-mesh, runtime, renderer, stately | 5, 2, 79, 5 passed |
| spatial-kernel geometry, semio, inferences, layering, brepjs | 47, 10, 22, 5, 41 passed |
| tool-pick, world-handle-drag (`SEMIO_CAD_ONLY_FILE`) | 30, 29 passed |
| `⌨️engagement-keys` | 58 passed |
| `👆️engagement-pointer` | 3 passed, 10 failed |

The World3dHost runs also need `SEMIO_VITEST_POLICY` and `SEMIO_TEST_LEVEL=long`.

Open, not in the core-typescript row:

- `👆️engagement-pointer`: the test (changed 18:10) expects `unitsPerPixel`, release and finger gestures from `useActiveUtilityState`; the hook (18:03) does not send them yet, although `📐️working-plane` already returns `unitsPerPixel`. In progress by another worker or not yet synced.
- `tsc -p cad-typecheck.tsconfig.json`: 14 errors left. 12 are in `🧰️framework/🔨️modules/🖱️ui` (erasable syntax, `unknown` types). `🧠️semio/🌊️session` cannot resolve `@semio-tech/s-spatial-kernel-semio-session`, and its TypeScript package does not export the type `BrowserGeometrySession` that the spatial-kernel test dependencies import.

Defects fixed in this run: sequential `let`, integer-only indexing, non-finite vectors become null, degenerate part sides, null height keeps the authored one, wedge wall pieces, mitred openings, `raise` effects, scene attachment, host frame direction, selection record bounds and figures, extrusion distance sign, event target records, commits resolve live snapped vertices, empty curve commits, fillet/chamfer target parameters in the brepjs oracle, filled dimension areas in any plane.

## Engagement pointer merged with the working plane (2026-12-22)

Commit 782 held the engagement working plane and gestures; edits made on the older version had dropped it from `👆️active-utility`, `🔸️handle-pointer-up`, `World3dHost/🟦️.tsx` and part of `🔭️scene-schema`. All four are rebuilt from HEAD plus the pointer axis, preview revision and tool pick.

- Pointer point: a `pointer-axis` record wins, else the working plane of the selection, else the ground. `unitsPerPixel` is the working-plane pixel size at the cursor (0 when the ray misses it), as the native host sends it. An axis the ray runs along sends `position: []`.
- `revision` is on down, move and up, and is part of the move de-duplication.
- Tool pick: claimed through the second argument of `handlePointerDown`, after the gesture recognizer, so pinch is still seen. A mouse picks on the press; a finger picks on release, and a long press, a second finger, travel or `pointercancel` drops it. Alt+press orbits and picks nothing.
- `WorldViewFit` is left out: HEAD imports `./🔍️view-fit/🎥️flight.tsx`, which is in neither HEAD nor the working tree.

Runner: `sh cad-vitest-world3d.sh <file> <name>` (`bun:test` suites run through a vitest stand-in).

Passing: tool-pick 36, engagement-pointer 16, component 25, modelling 46, pointer-plane 1, world-handle-drag 29 and the other World3dHost and `world3d-*` suites not listed below.

Failing, not from this merge as far as inspected: gesture-bar 3 of 6 (new test; the host does not render `GestureBarV1`); world3d-camera-framing 1 and `🎨️mesh-render` type error (`fitCameraFromBounds` has no `size` parameter); authored-edge/face/vertex suites (they import `resolveReferencedMarqueeComponents`, which exists nowhere); world3d-interaction 1 (orbit debounce), world3d-camera-and-paint 2 (`getServerSnapshot`), long-press-suggestions 1 (file URL); keyboard and marquee-activation need `bun:sqlite`.

## Round parts (`shape: "cylinder"`), 2026-12-22 late

- Display model: `BoxPart.shape`, refusal of unequal sides, `rise`, `mitre` and unknown shapes, `roundPartAxis`, `boxPartVolume` = pi d²/4 h.
- Renderer: a part with the shape previews as a 64-segment cylinder with only the two rim circles as edges.
- Commit: `construct.parts` adds one exact cylinder solid (no faceted topology). A round opening in `construct.hosted` is refused; the contract does not say what it should do.
- Scene index: an exact upright cylinder is a host (axis start = end = centre, thickness = diameter, footprint measured to the circle) and offers only its two centres as snaps. `objectElement` frames extent-only objects as the scene-effects oracle does (column typologies at the axis base, spheres at the centre, a part of shape cylinder at the corner).
- Kernel: `solidPrimitiveAabb` reached a radius beyond both ends of a cylinder or cone; it now gives the exact bounds.
- Law "previewed parts equal committed body in bounds and volume" runs in the richness test over the commit, mitred-part and own round cases; committed volume of prisms is measured with three's `ConvexHull`.
- Still failing: figures `sweep2` and `networkSrf` "finishes with confirm (Enter) alone". The TypeScript kernel refuses these two commits on purpose (no geometry for them), so the dialog stays open.
- `repo test-file` on the actions module fails with `Failed to resolve entry for package "@semio-tech/s-spatial-kernel-semio-session"`, so the CAD TypeScript runs use the native vitest script.

## World3dHost after the overwrites of 21:05 to 21:16

- `handle-drag`: the winning version is a rewording of the same function; nothing to restore.
- `active-utility`: merged g1-m15's change (a finger adds to the selection while the gesture bar's toggle is on, `World3dPlanePick` in the pointer type) into the live file.
- `handle-pointer-up`, `scene-schema`, host component: nothing missing.
- Tests: tool-pick 36 (native, `repo test-file` exits 2: no Vitest config declares it), engagement-pointer 16, component 25, modelling 46, pointer-plane 1, gesture-bar 6, touch-orbit 1, two-finger-orbit 2, marquee-abort 5, multi-touch 4.

## `bsplinePoints` and `interpolatedPoints`, 2026-12-22 23:00

- New module `📐️geometry/🧮️expressions/🧰️functions/🌀️splines`: the math of the Rust brep engine's `control_point_curve_sync` and `smooth_curve_sync`; `count` samples (2..256) equally spaced in the curve parameter, both ends included, closed returns the first point as the last.
- New function operand kind for booleans.
- Richness test compares the samples with three's `NURBSCurve`; the oracle's expression fixtures pass (actions 878 passed, 2 failed as above, 12 skipped).
- Not done here: a live polyline length function and its approximate mark, and using the samples in the two curve definitions. The TypeScript commit kernels still build their own curves, which these samples do not follow.

## 23:05 to 23:20: overwrite merge and one spline for preview and commit

- `active-utility`: replaced at 23:05 by another machine's version; our pointer axis, `revision`, `claim` and press resets merged back onto it, theirs kept.
- `marquee-and-bridges`: the same delivery left `world3dMarqueePathActive` declared twice (file did not compile); removed the older one with `MARQUEE_ACTIVATION_PX`, kept the new one.
- `🖱️ui/🧱️elements/🌳️Tree/✏️rename` is imported but not on this machine, so `repo test-file` fails for World3dHost suites; they ran natively with the missing-module stand-in. `marquee-activation` could not run.
- A nurbs edge is now drawn and measured as the spline `bsplinePoints` / `interpolatedPoints` sample (Catmull-Rom removed). `nurbsCurveFromPoles` takes the degree; both TypeScript kernels pass it on; brepjs fits through the same samples.
- Tests: actions 879 passed, 2 failed (sweep2, networkSrf), 12 skipped; geometry 47; artifact 147; renderer 79; semio 10; brepjs 39 passed, 2 failed (fillet and chamfer path length against the commit fixtures, not touched here).

## Corner size and typecheck, 2026-12-22 late

- TypeScript fillet and chamfer used their own size (0.3 of the shorter edge) and ignored the written one. `cornerConnectorDiff` now takes `radius` / `distance`, measures it from the corner along both curves, and changes nothing without a size the curves can take.
- The e2e fillet row picks two adjacent edges (`re0`, `re1`): with `re0` and `re2` the lines meet about 1.32 beyond the far end of `re2`, and the default radius is too large for that angle. brepjs: 42 passed; artifact: 147 passed.
- tsc found a real defect in the round preview: the renderer's `THREE` port has no `CylinderGeometry`, so a `parts` preview with a cylinder would have thrown. `partGeometry` now builds it from triangles, with a test.
- After that, 16 tsc errors remain, none from these changes: 15 in `🧰️framework/🔨️modules/🖱️ui` (among them the missing `Tree/✏️rename`), 1 unresolved `@semio-tech/s-spatial-kernel-semio-session` (generated bindings not where its package exports point).
- actions 880 passed, 2 failed (sweep2, networkSrf), 12 skipped; renderer 79.

## Curve fillet/chamfer rule agreed with the Rust engine

Curves only, straight edges. Leg = corner to the far vertex of the edge. Refused: curved edge, parallel lines or lines that do not meet, corner beyond a far end, setback (`radius / tan(angle / 2)` or `distance`) larger than the shorter leg.

Correction: for `re0` + `re2` of the e2e "routes" model the lines meet at (4.9, 1.6333), about 1.32 beyond the far end of `re2`, not 0.12 as written earlier. The angle is 15.26 degrees and the largest radius 0.177.

TypeScript follows the shared cases (`🕹️interaction/🧪️tests/🧫️fixtures/📐️curve-corners/🔣️.json`): nearest pair of ends (bridge case removed), and every refusal is a `KernelRefusal` with code and en/de text that the runtime reports as `interaction.commitRefused`, with the largest size floored to three decimals.

Still different from Rust: picks are single edges, not wire end segments; without a radius or distance TypeScript changes nothing, Rust takes half the shorter leg.

Tests: brepjs 44, artifact 147. Typecheck: 14 errors, in the framework UI module and the unresolved semio-session package.

## Action line and value rows (real Window in jsdom)

Test `🛠️ShellHelpers/🧪️tests/⌨️tool-line/🟦️.tsx`, fixture `🛠️ShellHelpers/🧪️tests/🧫️fixtures/⌨️tool-line.json`, renderer react config: 35 passed. It runs every key row with a program that echoes the line and with one that has not answered yet.

Fixed: keys from a dialog unfolded the line and Escape there aborted the tool; characters were lost while the program had not echoed; Enter from the viewport left the line filled; Space submitted a name such as `width 1.2` in a keyed tool; a click on a value row did not focus a folded line; value row names were written twice and had no pressed state in the unfolded pane; an ambiguous name was invisible while the Actions pane was folded (CAD guest rows are now `engagement-step` and, for a complaint, `engagement-result`; Rust not compiled).

Also: Escape clears typed text first only while a tool runs. On a narrow window where only one pane fits, a tap on a value row unfolds the line and so folds the Actions pane.

Other runs: Window component 26, entry line 1, locale-retirement shell suite 570 passed and 8 failed (icon hover, panel and tree styling, ghost dimming; not compared with a run without these changes). Typecheck: no error in the files changed here.

## Engagement schema (request from `native-viewport/report.md`, 2026-12-23)

`World3dHost/🧬️schema/🧭️engagement` now has `selection.toolPick`, `revision`, `surfaceId`/`windowId`, the `worldToolPick` arguments, an empty `position` and `unitsPerPixel` 0. Fixture `🧪️tests/🧫️fixtures/🧭️engagement-messages.json`. Not run yet:

1. `🌐️World3dHost/🧪️tests/🧭️engagement-schema/🟦️.ts` (new, registered in the renderer react config)
2. `🌐️World3dHost/🧪️tests/👆️engagement-pointer/🟦️.ts` (now validates the sent arguments of its axis rows)
3. `🌐️World3dHost/🧪️tests/🎯️tool-pick/🟦️.ts` (unchanged, same vocabulary)

No Rust test reads the new fixture. The wgpu `worldToolPick` shape is taken from the unapplied `01-tool-pick.patch`.

## The 8 failures of the wider shell suite (by reading, nothing run)

None is caused by the WindowSearch, Window, Engagement or route-and-chrome changes: the failing tests render Panel, Pane, GhostProvider, Tree with Slider, or read the stylesheet, and none of Panel, PanelGhost, WindowChrome or WindowPane imports a changed file.

| Test | Reading |
|---|---|
| icon hover keyframes | `🖌️ui/🎨️.css` equals HEAD and has no `[data-icon="activity"]` rule |
| panel stack clips its payload | `Panel` adds `overflow-visible` for a chrome-hosted bar, which replaces `overflow-clip`; component equals HEAD |
| panel chip-cap glass | `Panel` and `WindowChrome` equal HEAD; stale or broken at HEAD |
| GhostProvider (4) | `PanelGhost`, `WindowPane` and the tests equal HEAD; cause not determined |
| tree property slider width | the test expects a `60%), 60%) max-content` grid, HEAD's constant gives `60%), max-content)`; `Tree` itself has uncommitted changes of others |
