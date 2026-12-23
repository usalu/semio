# core-rust: interaction richness in Rust

Nothing here was compiled or tested. No cargo was run. The only checks run were read-only Python scans of the assets.

Paths: CAD = `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad`, B = `CAD/🏅️standards/🔖️1/🪆️subsets/✳️any`, E = `B/✏️editor/⚙️engine/🕹️interaction`, OS = `🧰️framework/🛍️products/💻️os/🔨️modules`.

## Files

Spec crate (`CAD/🎬️interaction-spec`):
- `🦀️.rs`: new `Expr` kinds and `definition`, `ExprFunction`, `scene.snap`, `scene.host`, new display items, `definitions`, `localized_labels` with readout row labels.
- `🧮️evaluate/🦀️.rs` (new): by-reference evaluator, `DefinitionPass`, evaluation counter.
- `🔖️definitions/🦀️.rs` (new): name to index resolution and the hand-written `FromValue for InteractionSpec`.
- `🧪️tests/🔬️unit/🦀️.rs`: expression-function fixture, definition tests, `ExprEnv` literals.

Engine (`E`):
- `🦀️.rs`: compiled spec lookup, scene effects, `click`, `attach_scene`, new commits, preview entry points.
- `🔎️index/🦀️.rs`, `🖼️display/🦀️.rs`, `🏗️construct/🦀️.rs` (new).
- `🧱️results/🦀️.rs`: `CreatedObject.attributes`. Literals updated in `📏️measures`, `〰️curves`, `🧪️tests/🧾️commits`.
- `🧪️tests/🧲️richness/🦀️.rs` (new), included from `🧪️tests/🔬️unit/🦀️.rs`.

Editor callers (`B/✏️editor`):
- `🧰️kit/🦀️.rs`: replacement entries keep element identity, `cad.attributes` property set, `cad_attach_scene`.
- `🎮️commands/🤝️engagement/🦀️.rs`: attaches the scene, uses `click` on pointer down.
- `🎭️modes/✏️edit/🦀️.rs`: annotation layer, preview items, readout status rows.

Framework (tone on preview lines):
- `OS/♾️infinite/🌍️world/🗃️model/🧬️scene-records/🦀️.rs`: `WorldEngagementPreviewRecord.tone`.
- `OS/♾️infinite/🌍️world/🌉️bridge/🖌️overlays-and-gumball/🦀️.rs`, `OS/♾️infinite/🌍️world/🎛️host/🎬️render/🦀️.rs`: theme tone colour.
- `OS/♾️infinite/🌍️world/🎛️host/🧪️tests/🔬️unit/🖼️reference-and-pick-lane-laws/🦀️.rs`: calls updated, one test added.
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔭️scene-schema/🟦️.ts` and `.../🎯️marquee-and-bridges/🟦️.tsx`: React paints the tone.

## Design

- Named definitions: decode resolves each reference to the index of an earlier definition (unknown, later, own or duplicate name fails). `DefinitionPass` has one slot per definition, filled on demand with no outer variables. A new pass is made per guard, effect, display evaluation and commit.
- Specs are decoded once per process (`OnceLock`) and shared.
- Scene index: spatial hash built once per scene revision, shared by `Arc`, attached to the session as a value-ignored field. `probes()` counts feature visits.
- `construct.parts`: boxes become parametric objects. Any invalid row refuses the whole commit.
- `construct.hosted`: the host is consumed and recreated under the same id with exact cut topology, plus the parts, as one replacement, so it is one undo step. Openings on a flush face are extended by 10 mm outward so the boolean cuts through.
- Grid step is 1.0 m, taken from the TypeScript scene grid spacing.

## Drawing chain (Rust edit mode to pixels)

I confirmed core-typescript's finding by grep: only a story and tests import `B/✏️editor/⚙️engine/📺️renderer`.

Edit mode `B/✏️editor/🎭️modes/✏️edit/🦀️.rs`: preview and annotations assigned at lines 411-413, published through `scene_surface` at 436 (splits lanes, `OS/🔌️plugin/🪟️window/🦀️.rs:236`), `annotation_layer` at 452, engagement status at 503-558.

| Item | Produced as (E/`🖼️display/🦀️.rs` `viewport`, line 459) | wgpu draws it | React draws it |
|---|---|---|---|
| dimension | annotation `Dimension` | `OS/♾️infinite/🌍️world/🎛️host/🔄️sync-and-overlay/🦀️.rs:572`, called `🎬️render/🦀️.rs:399` | `🌐️World3dHost/📏️modelling/🟦️.tsx:392`, used `🌐️World3dHost/🟦️.tsx:236` |
| angle | annotation `Angle` | same | same |
| toned or valued label | annotation `Label` with leader | same | same |
| snap | annotation `Snap` (marker and text) | same | same |
| polyline | preview `segment` items (hatched when filled) | `.../🌉️bridge/🖌️overlays-and-gumball/🦀️.rs:277`, called `🎬️render/🦀️.rs:217` | `🎯️marquee-and-bridges/🟦️.tsx:186`, used `🌐️World3dHost/🟦️.tsx:448` |
| parts | preview `box-preview` items | same | same |
| readout | `WindowEngagement.status` rows `cad-readout-{id}` | `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/🧰️window-actions-and-commands/🦀️.rs:284-295` | `.../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx:566` |

Labels with role `prompt` and no values are not repeated in the viewport.

## Coordinator's six points

1. Numbers compare by value: done, expression-functions fixture.
2. Non-number operands give null or false: done, same fixture. The simulator already applies these semantics to the assets.
3. `flatten`: done.
4. Rounding, snap priority, host axis, unsigned angle: done, expression, scene-effects and display fixtures.
5. Declared `set.*` handler first: Rust has no built-in length lock; a typed `SetLength3` reaches the handler (test).
6. Click without a move: `click` applies the move first (test).

Fixtures read by Rust tests: expression-operators, expression-functions (spec crate); display-items, scene-effects, commits, named-definitions (engine).

## Unverified and open

- Nothing compiled. Signatures were checked by reading.
- The p95 test is `#[ignore]` and was never run. It uses the largest embedded asset and 1,000 walls.
- Recreating a consumed id through Remove plus CreateDerived was not verified against the event store, including undo, reload and export. Relations that point at the removed element may be dropped.
- The React tone change was not typechecked.
- Readout tones show as text prefixes, not colour.
- Not done (marked "later" in the contract): mitred or ring part forms, existing openings in the `scene.host` result.
- Assets are still being edited by others: `simulate-interaction.py --check` reported 43 of 63 files failing at the time of writing. A separate scan found no definition reference in the 63 assets that the Rust decoder would refuse.

## Cut host through the whole editor, then V1 to V9 (2026-12-22, nothing compiled or tested)

`E` = `✏️editor/⚙️engine/🕹️interaction`, `I` = the artifact's `🎬️interaction-spec`.

### Cut host
- `✏️editor/🧪️tests/🔬️unit/🧱️hosted-openings/🦀️.rs` (new, in suite `🪢️commands-engagement`): cut in place, undo and redo, pack reload, STEP export and import volume, second opening, rotated and scaled wall, kept relations and foreign property sets, splitting door.
- A re-created id is now `CadToolEntry::Reshape` (mutation `SetElement`), not remove and create, which moved the element, rewrote its class and lost `spatial_id`.
- An opening that leaves more than one body is refused (`OpeningSplitsHost`).
- `E/🚫️refusal` (`RefusalReason`, `CommitRefusal`, EN and DE) replaces every English commit error; `✏️editor/🧰️kit/🪧️step` (`CadStep`) replaces the English step strings.

### V1 to V9
- V1: `PartBox.rise` and `corners()`; a sheared part is previewed as its twelve edges. The solid is kernel-commits'.
- V2: `when` on both entry rows; a bare number goes to the first offered row, and is ignored when every row of the state is withheld. Rust draws no list of offered rows, and `lengthEntry` has no Rust reader.
- V3: call function `field`. V4: `exists` is false for null (the other rules already held).
- V5: selection records carry `length`, `area`, `volume`, `point`, `start`, `end`, `direction`. A one-bar curve is now kind `edge`, as the simulator says and the assets compare. Area and volume come from the extent box, so a cut or boolean solid is overstated.
- V6: effect `scene.wires` on `SceneIndex` (curve bars of the visible objects).
- V7: the keyed `command.addSelection` is gone; box actions read `params.point` before the event point. `selectionBboxCenter` already behaved.
- V8: `commit.repeat` and `commit.carry`; `CommitRun.restarted` keeps the commit's step text.
- V9: nothing to remove in Rust.
- Tests: `E/🧪️tests/🪜️vocabulary` against `I/🧪️tests/🧫️fixtures/🪜️second-vocabulary` (kinds rise, wires, when, expression, repeat; kind commit is kernel-commits').

### Unverified or open
- Everything above is uncompiled.
- `E/🧪️tests/🧾️commits` (kernel-commits) still needs `observed.rejected` to take a `CommitRefusal`, unless already updated.
- No asset used `commit.repeat` or `scene.wires` when checked, so neither has run through a shipped tool.
- The three `E/🧪️tests/🔬️unit` expectations named under "Requests" are updated (circle prompt, four selected objects, dangling `fromStates` on an inline spec).

## Exact measures, typed lengths, whole-curve wires (2026-12-22, nothing compiled or tested)

- `E/📐️quantities`: `exact_measures(scene, id)`: wire length, planar area of a closed wire or plane, kernel volume of a solid (the call `measure.solidVolume` makes). Mesh-only objects and non-plane sheets have no member. Extent-box area and volume are gone. `SceneIndex::measured` computes each object once per scene revision; `uses_scene` now also covers states that take a selection, so the index is attached there.
- `E/⌨️typed`: `lengthEntry` and offered values. A bare number goes to the first offered scalar row, else the state's own `set.*` handler, else `set.length` for the length row. The typed point runs `pointer.move` then the row's `commit` (default `pointer.down`, else `confirm`) with the scene detached, so no snap moves it; authored angle constraints still apply. `offered_values` feeds `cad-value-*` status rows with label, value, unit and range in EN and DE. `set.<field> <n>` parses for every field.
- A state with a `set.*` handler of another field (slab `edge_end`: `set.thickness`) takes the bare number there; the edge length is then typed as `set.length <n>`.
- Tests in `E/🧪️tests/🪜️vocabulary`: cut wall, cylinder and sheared part against closed forms and the committed volume, computed once; typed length direction and maximum; value row text; a name for every typed value of the catalog; a curve as one wire; a circle measured by its closed form.
- Cargo: no crate and no dependency edge added by core-rust. The `🚪️io/🗺️spatial` `Cargo.toml` shows as modified in git but is not ours.
- Enum review (text level, not a compiler): the matches on `Expr`, `DisplayItemSpec`, `CommitOutcome`, `CadToolEntry` and `Quantity` that have no wildcard list every variant; `Effect` matches all have one.
- editor-input owns `⌨️line`, `keyed_transitions`, the submit order and `possible_engagements`.

## V8, V10, V11 and the curve objects (not compiled by core-rust)

- Curves are one object with exact wire topology (`E/🧵️wires`, kernel-commits, who also moved `🔎️index` onto it). Curve `length` comes from the pieces; `area` only for a closed polygon or a full circle. Closed curves with other arcs or splines show no area.
- V8: `CommitSpec.repeat` is `Option<Repeat>`; `Repeat` decodes `true`, `false` or an expression, asked of the committed context. The line asset still says `true` (tool owner). The schema's `carry` rule still demands `repeat` to be the constant `true` (oracle).
- V10: `markers` shows `items` with localized `text`, drawn as label annotations; two decimals only for fractions.
- V11: `entity-highlight` takes one id or a list; the viewport draws each entity's outline from the scene index, because neither renderer draws the `entity-highlight` preview item. A display with a highlight now attaches the index.
- `placeBeam`/`placeRailing` removed from the `curve.line` commit branch. Empty submit acts as key `f` (editor-input, kit `engagement_submit_entries`).
- Review against editor-input: every `WindowEngagementPossible` literal in `🧰️framework` and `✏️s` names `shortcut`; CAD tests select status rows by id, so `cad-keys` breaks none; `CommitOutcome::Curves` is matched in kit, engine and the commits test.

## Compile review of kernel-commits and editor-input (read-only; nothing compiled)

Fixed:
- `brep/🛠️operations/🔁️transform/🦀️.rs`: `#[cfg(test)]` had moved onto `use …Curve3`, which non-test code needs.
- `✏️editor/🧰️kit/🦀️.rs`: `#[cfg(test)]` had moved from the `include!` of the notice tests onto `mod step`, leaving `pub use step::CadStep` without its module outside tests.
- `window-engagement/⌨️keys/🧪️tests/🦀️.rs`: the fixture path climbed one directory too far.

Uncertain or cosmetic:
- `✏️editor/🧰️kit/🦀️.rs`: a broken half doc comment precedes the doc of `replacement_entries`.
- The wgpu shell diff also holds changes from other work (dock path memory, agent bridge); only the engagement key handler was reviewed.

## Sweep, polygon defect, normals, signed extrusion (nothing compiled or run)

- `🎬️interaction-spec`: `angle` takes `sweep`; `polygonDefect`; `polygonArea` is the area in the outline's own plane, null with a defect.
- Engine `🖼️display`: a turn of 180 degrees or more is drawn as two arms, chords of at most 5 degrees and a label; below that as the viewport angle annotation.
- Engine `📐️quantities` `outline_normal`, carried as `normal` in selection records (contract V5 updated).
- `command.assignExtrusionDistance` stores the signed share along the direction; `extrude_curves` accepts negative distances and refuses only zero; a dragged cylinder height is the z component alone, downwards allowed.
- Open: the refusal text for a zero distance still says "positive"; `extrudeCrv.json` assigns `abs(...)` on pointer move and guards `distance > 0` (asset owner); the extrusion preview with a negative distance is unchecked.
- `mitre`: not started, waiting for kernel-commits to name the shared part definition.

## Mitre, zero refusals, extrusion orientation (nothing compiled or run)

- `PartBox.mitre` (`[start, end]`, default `[0,0]`): read refuses non-numbers and `width + end - start <= 0`; `value()` prints it only when set; `corners()` is the one corner formula. A mitred part previews as its 12 edges.
- The preview lane holds wireframe lines only: a parts preview has no mesh, bounds or pick target of its own. Those come from the committed solid.
- `extrude_curves`: a closed flat curve is always extruded along the side of its drawing normal (translated first when the distance goes against it), so the sheet's normals point outward for either sign and either drawing direction.
- Nothing draws `previewKind: "extrusion"` in the wgpu viewport; the extrusion preview is the axis segment, dimension and tip point.
- Height zero is refused (`zero-height`) for the box and the cylinder; a negative height builds downwards. Zero extrusion distance is `zero-distance`. The box footprint no longer raises a zero height to 1 cm.
- Remaining clamps: box width and depth 0.05, `solid_object` 0.02 per side.
- Open: a mitred wall's origin/extent is the bounding box of the prism, so centre-line ends derived from extent in `scene.host` include the overhang. No Rust test reads `📏️selection-measures` yet.

## scene.host axis, size limits, dead branches, measures test, pointer axis (nothing compiled or run)

- `scene.host` takes a mitred part's centre line from its persisted topology (oblique end faces), not its bounding box. Snap corners of such a wall are still the box corners.
- No silent minimum sizes: box sides, radius and height at or below 1e-6 are refused (`zero-size`, `zero-radius`, `zero-height`); mesh and export builders no longer raise extents to 5 cm.
- Removed: `commit_from_2_points_and_height`, `base_plate_from_surface`, `quaternion_from_x_to`, their dispatch arms. The `placeXFrom2PointsAndHeight` action assets of aec.building and concrete still exist and are listed by their typologies (not part of the deleted 34).
- Test added for `📏️selection-measures`.
- Pointer axis: `StateDefSpec.pointer_axis`, JSON schema entry, engine `pointer_axis`, preview record `pointer-axis`, framework `world3d_drag_axis_point` and `world3d_axis_pointer`, `plan_world3d_engagement_pointer` takes the drag point. Not done: no asset declares `pointerAxis` yet (tool owners); the React host is core-typescript's.

## Queued from building-area (not implemented; Rust is frozen until compile results)

- `scene.host` with `"by":"footprint"`: candidates whose rotated plan box contains the point or is within tolerance, underside `>= point.z`; lowest base wins, then scene order; record adds `top`.
- Optional common `height` on a `parts` display item and on `construct.parts`, replacing `extent[2]` of every part.
- Confirmed by reading: slabs are indexed as hosts (every visible solid is), but `host_at` measures to the long axis, so a click off that axis misses.

## Pending after the freeze: oracle's new fixtures

- `🧲️scene-effects` has 2 cases with a `pointerAxis` field. `scene_effect_fixture_snaps_and_finds_hosts` does not put it on the synthetic state, so those 2 cases will fail until the test does.
- `📐️mitred-parts` (corners, volume, refusals, openings) has no Rust reader yet; the 3 mitre cases in `🧱️commits` are unchecked against Rust.

## Test-only batch after release (nothing compiled or run)

- Engine `🧪️tests/🧲️richness`: the scene-effects test puts the case's `pointerAxis` on the state; new test reads `📐️mitred-parts` (corners, per-part and total volume, refusals, openings); the commits fixture test now also checks a mitred part's persisted solid (vertices are the part's corners, volume). This supersedes the two "pending" points above.
- The three mitre cases in `🧱️commits` matched the Rust code by reading: bounding box equals the part for `start >= 0 >= end`, the zero mitre stays a primitive box, `width + end - start <= 0` is refused.

## Batch 2026-12-22 18:05 (pointer revision, prompts, common height, openings); not compiled, not tested

- Pointer revision: `E/🦀️.rs` (`pointer_revision`, `outdated_pointer`), `E/🖼️display` (`revision` on the pointer-axis item), `revision` on `worldPointerDown`/`Move` (`C/🎮️commands/🤝️engagement`, `C/⌨️command-from-action`, dispatch test fixture). An outdated event is ignored; no ray is sent. wgpu: `WorldEngagementPreviewRecord.revision`, `world3d_drag_axis_point` returns it, `plan_world3d_engagement_pointer` carries it in `numbers[7]`, publish adds `revision`.
- Prompts: `when` on display `label` (I/🦀️.rs, schema); `E/🖼️display::shown` omits failing and repeated prompts; `state_prompt` takes the first holding one.
- Height: `height` on the `parts` item and `construct.parts` (I/🦀️.rs, schema, display, construct `raised`).
- Openings: `E/🧲️scene` (`Opening`, `openings_from_text`, `openings_attribute`, `CommitScene.openings`), `E/🔎️index` (`host_axis`, `host_span`, `openings` in the host record), `E/🏗️construct` (`recorded_openings`), `E/🚫️refusal` (`opening-overlaps`), `E/🔄️transforms` (rotate copy and mirror keep the record), `C/🧰️kit` (read into the scene, merge `cad.attributes` on reshape, copy and duplicate keep them), `overlaps` call (I/🦀️.rs, evaluate, schema).
- Difference from interaction-result-previews.md section 6: fractions are resolved by the index and the commit, not by the kit; `CommitScene.openings` holds fractions.
- Test added: `E/🧪️tests/🧲️richness` opening record / touching / overlap. No reload-and-undo test for the record yet.
- Unverified: record survives save/reload and undo through `SetElement`; sheared or per-axis scaled copies under new ids lose the record; a mirror without keepOriginal on a y-axis host merges correctly.

## Opening record follow-up, 2026-12-22 18:08; not compiled, not tested

- `construct.hosted` also refuses openings of one request that overlap each other.
- Tests: `C/🧪️tests/🔬️unit/🧱️hosted-openings` (record through model pack reload, undo, redo, a per-axis scaling; a rewritten `cad.attributes` set keeps what it does not name), `E/🧪️tests/🧲️richness` (overlap inside one commit).
- Correction to the risk listed above: scaling and shearing do not create new ids (`scale_selection` reshapes under the same id, so `C/🧰️kit` keeps the record by merging `cad.attributes`). New-id copies are move/copy, duplicate, rotate-keep and mirror-keep, and all four keep it. A boolean result is a different body and drops the record deliberately.
- Not covered by a test: the directional (sheared) scaling path itself and the copy paths.

## `sum(list)` and new fixtures, 2026-12-22 18:11; not compiled, not tested

- `sum` in `I/🦀️.rs`, `I/🧮️evaluate` and the schema, written by one command; covered by the shared expression-functions fixture through the existing unit test.
- Test only: `E/🧪️tests/🧲️richness` reads recorded openings from fixture scenes and the `💬️prompts-and-revision` fixture. Its revision cases apply the comparison in the test (synthetic specs are not registered, so `outdated_pointer` itself is not called).

## `freeIntervals` and `nearestInterval`, 2026-12-22 18:15; not compiled, not tested

- `I/🦀️.rs`, `I/🧮️evaluate` (`free_intervals`, O(n log n); nearest is O(n)) and the schema, written by one command; ties take the lower interval (tolerance 1e-9).
- Covered by oracle's cases in the shared expression-functions fixture through the existing unit test. A Python copy of the algorithm agrees with all 28 direct cases; the Rust itself has not run.

## Changed expectations after round 7, with evidence (2026-12-22)

Evidence "replay": `simulate-interaction.py` (independent, standard library only) run on the same asset, the fixture scene and the same script. Wall-hosted replays use the prelude wall as one scene object (origin `[0,-0.1,0]`, extent `[5,0.2,2.7]`).
None of the rows below is verified by a Rust test run yet. Cases are indices of the commit fixture.

| Case | Old | New | Why the engine is right | Independent evidence |
|---|---|---|---|---|
| 57, 58 placeColumn (input unchanged) | origin = profile corner `[19.85,0.85,0]` | origin = axis base `[20,1,0]` | The committed PART has corner `[19.85,0.85]` and is centred on the click. A column typology is a cylinder, and `CadObject.origin` of a cylinder is its axis base (`cylinder_prim` is round about its origin; viewport, export and the scene index `[-r,r]` use that). | Replay 57: part `[19.85,0.85,0]`+`[0.3,0.3,3]`. Hand: `19.85+0.15=20`. Same convention in the passing `solid.cylinder` case (origin = picked centre). |
| 120, 122, 124, 126 RC column | origin `p-0.15` | origin `p` | as above | Replay 124: part `[0.85,7.85,0]`, extent `[0.3,0.3,2]`, so axis `[1,8,0]`. |
| unit `reinforced_concrete_column_…` | `[0.85,0.85,0]` | `[1,1,0]` | as above | Hand: clicked `(1,1)`. |
| 73 placeWall | origin `[1.055,0.917,0]`, extent x `0.3606`, yaw `0.588` | origin `[1,0.9,0]`, extent x `0.3`, yaw `0` | The second pick `(1.3,1.2)` lies `0.2` (< tolerance `0.25`) from the mid-depth axis `y=1` of `box-a`, so the run ends at `(1.3,1)` and really runs along x. The object does carry its direction: cases 71, 72, 74 (yaw not 0) passed the orientation check. | Replay 73: snap `{point [1.3,1,0], kind edge, id box-a}`, part `[1,0.9,0]`, yaw `0`. |
| 81 placeBeam | origin `[1.083,0.875,2.5]`, extent x `0.3606`, yaw `0.588` | origin `[1,0.85,2.5]`, extent x `0.3`, yaw `0` | as 73 | Replay 81: same snap, part `[1,0.85,2.5]`, extent `[0.3,0.3,0.5]`. |
| 39 primitive.box (INPUT changed, rule unchanged) | third pick `(0.4,2.8)`, across `2` | third pick `(1.2,3.4)`, across `2` | The old pick lies `0.2` from wire `n3` (`y=3`) and snaps to `(0.4,3)`, so across is `2.16`. The new pick is farther than `0.25` from all geometry. | Replay of the old script: `cornerB [5,2.16,0]`. Hand: `(0.4,3)·(-0.6,0.8)=2.16`, `(1.2,3.4)·(-0.6,0.8)=2`. |
| 67-70 door, 75-78 window, 128-131 energy windows (expectation unchanged) | - | - | The bounds describe the recreated host wall together with the parts: `[[0,-0.1,0],[5,0.1,2.7]]`. The Rust HARNESS grew them from the host's local-frame mesh (`y` in `[0,0.2]`), so it saw `high 0.2` for doors and the part minima `-0.04` / `-0.025` for windows. It now applies scale, orientation and origin, as `pane_world_solids` does. | Replays 67, 75, 128: all parts lie within `y` in `[-0.1,0.1]` (door leaf up to `0.1`, window frame `±0.04`, energy pane `±0.025`). Hand: host origin `y=-0.1`, thickness `0.2`. |
| 145 transform.scale1d | outcome `scale` | `replace`, consumed `box-a`,`box-b`, 2 created, volume `32` | The axis `(1.5,1)->(3,2)` is no axis of the boxes; `origin`+`scale` per local axis cannot express the stretched solid, so exact topology replaces the objects. This is a geometry difference, not a naming one. | Hand: factor `3.606/1.803=2`, volume `2·(8+8)=32`. That undo is one step is by construction and not separately tested. |
| unit `building_beam_…` | exact `[0.15,0,2.5]` | within `1e-12` | yaw `pi/2`: `0.15·cos(pi/2)` is `-9.18e-18` in floating point | Hand. |
| `openings_cut_a_mitred_wall…` | key `opening-reaches-mitre` | `opening-reaches-mitre:<host>` | the refusal names its subject, as other refusals do | `RefusalReason::of` |
| `wires_join_the_selected_curves` | test built one wire per segment | one wire per contiguous run of one `object` (expectation unchanged) | `with_curves` takes whole curves | shared fixture `second-vocabulary` |

Open, not fixed:
- A rectangular or reinforced-concrete column previews as a box with `sectionWidth × sectionDepth` but commits a round cylinder of diameter `max(width, depth)` (`typology_mesh_kind`). Position agrees, shape and `concreteVolume` (`0.18` against a solid of `0.141` for `0.3×0.3×2`) do not. The engine should commit sectioned columns as boxes; needs a decision because `building.building.column` draws as a cylinder everywhere.
- `a_slanted_scale…`: `kernel.volume` of the stretched cylinder gave `5·pi`, exact `6·pi`; sent to kernel-commits.
- `scene.host` considers only the host typologies it is given (walls, slabs), never columns. The simulator, however, reads EVERY scene object origin as a box corner (`snap_candidates`), so snapping onto an existing column is off by its radius there; the Rust index uses the axis. For oracle.

### After the coordinator's decision: previewed equals built

This SUPERSEDES the column rows of the table above and its first open point: `construct.parts` now commits every box part of a cylinder typology (building column, reinforced-concrete column) as an exact prism (`🏗️construct` `part_objects`), so origin = minimum corner. The column expectations of the fixture and of the unit test are back to the original ones (cases 57, 58, 120-126; `[0.85,0.85,0]`). The mushroom column already built boxes. No current asset previews a round column section, so there is no cylinder path from parts. No asset changed.
New law in `🧾️commits`: for every fixture case with a parts preview, the union of the previewed parts equals the built bodies in bounds and volume (kernel volume for topology, the typology's primitive otherwise; the recreated host is not a built part). The meaning of `origin` per body is documented on `CadObject`. Not compiled yet.

### Round part (contract Requests)

`PartBox` reads and prints `shape`, refuses the forms the contract refuses, draws two circles and four verticals, commits an exact cylinder whatever the typology, and takes volume `pi d^2 h / 4`. The harness bounds of objects without topology now turn with the object. Open: the index knows a committed round part only by its bounds, so `scene.host` footprint distance to the circle and a `center` snap at base and top are not there; `CadObject` carries no shape, and reading it back from topology is not written. Not compiled.

## Native results, night of 22 December

- Round 10 (library, all CAD crates): exit 0, 0 errors, 943 units, 22 min.
- Engine tests (native13.11): interaction 92 passed, 1 failed, 1 ignored; interaction-spec 11/0; typology 24/0. The one failure is the new law on `transform.move/copy/rotate/scale3d` and the two control-point curve tools (6 of 148 cases).
- Law made precise afterwards, NOT compiled: transforms apply their outcome to the scene and compare the moved or copied bodies with the ghosts (count, bounds, volume); only a consumed id of a non-transform commit (the recreated host) is left out; a previewed line must end where the committed curve ends, and match its length when the curve is of degree 1. `point-markers` of both curve assets now have role `handle` (`simulate-interaction.py --check` passes on both; `verify-preview-law.py` 87/87, construct cases only).
- Gaps seen: the curve tools preview the control polygon, not the curve; `transform.mirror` and `scale1d` yield no preview parts at the commit, so the law does not cover them; the index does not treat committed round parts as circles.

## Next test rounds (by reading; counts are `test` attributes per crate folder, no sizes measured)

1. model 240, mutations 174, inferences 26, picking 46: pure crates, small dependency tree.
2. io 69, config 7, presence 3, transient 3.
3. kit 4, commands 1, modes 18, transform 10, panels 30, viewer 5.
4. editor (386 under its folder including the nested crates above, about 180 of its own): largest link, last.
host, testing and play have 0 or 1.
- Correction (shape-draw): in the two curve tools the polyline has role `control-polygon` (only its id is `preview`), so the line rule does not reach them; other helpers are now role `guide`. The curve itself can only be previewed with `bsplinePoints` / `interpolatedPoints` (in the contract Requests), which wait for the coordinator's approval.

## Spline sampling functions (approved, not compiled)

- `bsplinePoints(points, degree, closed, count)` and `interpolatedPoints(points, closed, count)`: `ExprFunction` in `CAD/🎬️interaction-spec/🦀️.rs`, evaluation `spline_points` in `🧮️evaluate/🦀️.rs` through `Brep::control_point_curve_sync` / `smooth_curve_sync` (the commit constructors) and `CurvePiece::point`.
- Null unless `count` is an integer 2..256, `degree` an integer 1..5 and the commit accepts the points. Samples at parameters `i/(count-1)` of the curve's domain; a closed curve ends on its first point.
- `semio-framework-3d-brep-engine` is now a dependency of the interaction-spec crate. Manifest graph read with a script: the brep closure holds no CAD crate (no cycle); the only dependent of interaction-spec is the interaction engine, which already depends on brep; typology and catalog crates depend on neither.
- Oracle cases are in `🧩️expression-functions`; the existing test `expression_function_fixture_evaluates_every_case` reads them.
- Open: "approximate" mark for the sampled length; real numbers (sampled against kernel length) still to be shown.

## Curve fillet and chamfer rule (saved, not compiled)

- Agreed with core-typescript and oracle: extend or trim the two straight end segments to their crossing; refuse `corner-unreached` only beyond a far end; refuse `corner-too-large` when the tangent length exceeds the shorter leg, naming the largest radius or distance (floored to three decimals).
- Rust: `🚫️refusal/🦀️.rs` (message, German decimal comma), `〰️curves/🦀️.rs` (largest size; tangent <= 1e-9 is `corner-size`), test `a_curve_corner_follows_the_shared_rule_and_names_the_largest_size` in `🧪️tests/🧾️commits/🦀️.rs` over the 14 cases in `🧫️fixtures/📐️curve-corners`.
- `re0` with `re2` (routes model): `corner-unreached`, the crossing (4.9, 1.6333) is 1.32 beyond the far end of `re2`.
- Open: the `edit.fillet` / `edit.chamfer` assets cap by curve length instead of the leg and let the unreached pair through to the commit.

## Two-crate split of the interaction engine (saved, not compiled)

- New crate `semio-s-artifact-cad-cad-interaction-commits` at `CAD/.../🕹️interaction/🏁️commits` (lib root; modules stay in their folders): wires, scene, operands, results, curves, solids, surfaces, measures, construct, quantities, refusal, transforms, plus the new cuts `🧊️parts` (PartBox, from display) and `🏠️hosts` (host axis and local box, from index). The engine depends on it and re-exports what clients use.
- Source size: commits 171,333 B, engine 138,964 B, limit 262,144 B. cad-next measured about 203,600 and 165,400 B after its patches.
- Engine tests stay in the engine crate (they drive interactions); the commits crate has none of its own.
- cad-next patches: context lines in `🦀️.rs`, `🔎️index`, `🖼️display` and `🏗️construct` moved, so re-check that the patches apply.
- Editor crate at 89 percent: next candidates are `📂️picked-import-job`, `📤️media-export-job` and the import retained-command tools (about 44 KB) into an import/export crate. Not done, their coupling to editor types is unread.
- Later, if the commits crate grows: `python3 -I prepared-interaction-scene-crate.py <repository root>` moves the shared scene side into a third crate (about 63 / 108 / 139 KB). Run once, not reviewed.
