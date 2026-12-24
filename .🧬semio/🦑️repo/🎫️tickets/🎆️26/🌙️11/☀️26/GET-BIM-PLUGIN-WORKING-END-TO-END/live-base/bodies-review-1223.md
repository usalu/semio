# Review of `bodies-frozen-1223.patch` and `history-id-check-frozen-1223.patch` (2026-12-23)

Read in `~/.frz/combo`; both patches reverse-apply there cleanly. Nothing was compiled and no Rust test ran. Marks: **(P)** computed or resolved by a script, **(R)** read in the source, **(I)** inferred.

`S` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `I` = `S/🧬️schema/💡️inferences`, `COV` = `S/🧬️schema/📏️authored/🧩️coverage/🦀️.rs`.

## Verdict
- **The bodies patch does not compile.** Two certain errors (1, 2), both small. The first is in the crate `spaces`, which most BIM crates need. The second is in the crate that holds all new tests.
- **Two requirements are not met:** wall openings that overlap or stick out are still not cleaned (4), and some elements vanish without a stand-in, a few without any finding (3, 5, 6).
- **The history patch: no defect found.**

| # | Severity | Finding |
| --- | --- | --- |
| 1 | blocks compile | `region_of` is defined twice in `energy_envelope` |
| 2 | blocks compile | `KINDS` has 34 entries and is declared with 33 |
| 3 | wrong result | a column cut by the plan has no stand-in in plan |
| 4 | gap | wall openings beyond the edge or on each other are dropped, not cleaned; the message does not say so |
| 5 | gap | a window or door with a valid frame but no mesh has no finding at all |
| 6 | gap | families without a stand-in, while the message promises one |
| 7 | wrong result | false "outline crosses itself" on any uncleaned plate with a round edge or hole |
| 8 | wrong result | a wall with a stand-in keeps volume, area, cost and energy |
| 9 | wrong result | a refused roof eave is reported as "built as a flat roof" |
| 10 | wrong result | family polygon: "not usable", although it is built now |
| 11 | gap | a refused region silently loses energy surfaces and section hatches |
| 12 | gap | speed: the region is recomputed and triangulated at every use |
| 13 | gap | the viewer copies all meshes per scene once one stand-in exists |
| 14 to 21 | minor | see below |

## Blocks compile

### 1. `I/🌡️energy-envelope/🦀️.rs` lines 33 and 278 (P)
The patch adds `use …::plan_kit::region_of;`. The file already has `pub fn region_of(room: &SpaceRoom) -> Option<Region>`. That is E0255, and calls with one argument (662, 751, 757) and with two (331, 355) now share a name.
**Fix:** `use …::plan_kit::region_of as covered_region;` and use it in 331 and 355.

### 2. `S/🚪️io/📤️export/🎨️svg/🎚️style/🧪️tests/🔬️unit/🦀️.rs` line 5 (P)
`const KINDS: [PlanKind; 33]` got a 34th entry, `StandIn`: E0308. It is in `incremental-tests`, the crate that also holds the new `outlines` and `coverage` tests, so none of them could run.
**Fix:** `[PlanKind; 34]`, or a slice.

## Wrong result or gap

### 3. No plan stand-in for a cut column (R)
`I/🗺️plan-linework/🏛️members/🦀️.rs` line 20. The branch `Cutting::Cut` draws the parts of the section and does nothing when there are none. Only the other branch calls `sheet.stand_in`. `classify` answers `Cut` for every column that crosses the cut height, which is the normal column.
**Case:** column from 0 to 2.8 m, cut at 1.2 m, custom profile that encloses nothing (a slanted line there and back): nothing in plan.
**Fix:** compute the parts before the `match` and draw the stand-in for every `cutting`.

Related: `Sheet::stand_in` (`I/🗺️plan-linework/🦀️.rs` 309) draws nothing when the hull is empty, so a slab or roof whose outline is a line has a box in 3D and nothing in plan. **Fix:** share the padded box of `stand_ins`.

### 4. Wall openings (R) — question E
`I/🪟️opening-frames/🦀️.rs` (`host_issues`) marks an opening that overlaps another, reaches past the end or the top, or touches a joined corner as invalid. `cuts_of` in `walls` takes valid frames only. So:
- the wall is **solid** where two windows overlap, and **both** windows are missing in 3D and plan;
- the volume counts the wall as solid there;
- the new uniting in `walls::faces` only ever sees openings that touch or nearly touch.

The task says cut at the edge and merge overlapping ones, on import too. For slabs and ceilings this is done, for walls it is not. The contract, section 1, also asks for it in the plane of the wall face.

**Is it visible?** An error is listed, but it does not say what happened: "Openings a, b overlap each other." (`messages` 83), likewise 80 to 82. Only `OpeningOutsideTrimmed` (111) says "cannot be cut out". There is no advice and no stand-in for the window.
**Fix:** cut every frame with a positive size and a host, clipped to the face and united by `covered`; keep the issue as a finding. Quantities must then use the united area. Until then, say in 80 to 83 that the opening is not cut out, its window is not shown and the wall counts as solid there, and what to change.

### 5. Windows and doors without mesh and without finding (R)
`I/⚠️diagnostics/📐️validity/🦀️.rs` 113 to 117: `missing_bodies` skips `Window`, `Door`, `Component`, `Mep`. For a valid frame nobody else looks.
**Case:** window type with `frame_depth` 0. In `I/🧊️element-solids/🚪️fillers/🦀️.rs` `lateral` has no width and the glass is `min(depth)`, so every part is skipped. The wall has a hole, the window is nowhere, no finding.
**Fix:** drop `Window` and `Door` from the exception; skip only those whose frame has issues or whose type is missing.

### 6. What can still vanish without a visible stand-in — question C
"Finding" is what the user gets instead.

| Element | 3D | Plan | Finding |
| --- | --- | --- | --- |
| Ramp without body | none | none, or its normal outline | often `body.missing`, which promises a stand-in |
| Window, door, invalid placement | none | none | yes, without the consequence (4) |
| Window, door, valid but empty | none | symbol only | **none** (5) |
| Component whose family gives no solid | none | none | names the family, not the component |
| MEP element | none | not checked | `mep.degenerate` |
| Column, cut by the plan | yes | **none** (3) | yes |
| Slab, ceiling, roof with an outline that is a line | yes | **none** (3) | yes |
| Hosted railing (its own `path` is empty) | none | not checked | `body.missing`, which promises a stand-in |
| Railing with height 0 or less | none | its path | the same |
| Wall sweep with a sound profile but an empty mesh | none | none | `wall-sweep.no-run` or `body.missing` |
| Wall, beam, curtain wall, stair with a failed body | yes | drawn as if sound | yes |
| Unknown type, no thickness, no height, storey missing | none | partly normal | yes; allowed by the contract |
| Every element with a stand-in, in sections, elevations and glTF | none | | no note in the drawing or the glTF file |

`stand_in_of` returns `None` for the first group at `I/🧊️element-solids/🫧️stand-ins/🦀️.rs` 94. The text of `BodyMissing` ("A stand-in shows where it is") is wrong for all of them.
**Fix:** add a box for ramps (path and width), hosted railings (host edge), components (placement), windows and doors (cut rectangle); or word the message by whether `entry.stand_in` exists.

### 7. False warning on round plates (P)
`COV` 353 and 371. `plain` uses `loops::area`, exact for arcs. The regions are polygons with a chord error of 1e-4 m. The difference lands in `resolved` and `moved`, and the limit `NOTABLE` is 1e-4 m².

| Circle radius | Difference |
| --- | --- |
| 0.2 m | 0.8e-4 m² |
| 0.3 m | 1.25e-4 m² |
| 0.5 m | 2.1e-4 m² |
| 5 m | 20.8e-4 m² |

**Case:** slab with a round shaft of 1 m diameter and a duct opening that shares the slab edge. Nothing is wrong and nothing moves, but the user reads "The outline of … crosses or repeats itself … Redraw the outline". With two overlapping openings the same false text appears next to the right one. No fixture combines arcs with unclean input.
**Fix:** compute `plain` from the flattened rings before noding. Add a fixture with a round hole and a hole on the edge.

Also: a crossing **opening** is reported as "The outline … crosses itself" (fixture `slab/crossing-hole` expects exactly that). Split `resolved` into outline and openings.

### 8. Wall with a stand-in still has numbers (R) — question D
Not consistent. `quantity_value` (`I/🕸️model-graph/🧮️compute/🦀️.rs` 495) returns nothing when the solid of the element has a stand-in, but the `Quantity` node of a wall has no `Solid` parent (`🧭️plan` 270), so the check never sees it. The message says "it has no volume or area"; schedule, totals, cost and property panel show both. The energy envelope also keeps the wall surfaces, while the new gbXML note says it "bounds no space". IFC writes no quantities, which is right.
The same holds for a column (no `Solid` parent) when only the tilted section fails.
**How often:** only when the triangulation of a wall face fails, so rare; but this is the case the rule is for.
**Fix:** add `Solid(Wall)` and `Solid(Column)` as parents of their quantity. That costs nothing in the full run and one solid in a quantities-only run.
Checked and right: slab, ceiling, roof, beam, stair, railing, sweep and curtain wall show no number; clash sets, sections and glTF read `element_solids` or an empty solid; IFC writes the element without a shape.

### 9. Roof whose eaves are refused (R)
`I/🧊️element-solids/🏠️roofs/🦀️.rs` 228: every empty `eaves` becomes `DegenerateFootprint`. If the footprint is sound but uniting the grown eaves is refused, the user gets a **warning** "has a footprint without area and is built as a flat roof", while nothing is built. `explains` accepts `RoofFlatDegenerate`, so `body.missing` is not added.
The text is false for a real zero-area footprint too (older, but now next to a stand-in).
**Fix:** return `refused` from `eaves_of`; take `RoofFlatDegenerate` out of `explains`; correct the text to "nothing is built".

### 10. Family polygon that crosses itself (R)
`I/🧬️families/🧊️solids/🦀️.rs` 122 now builds every part but raises `FamilyIssueCode::Outline`. The panel says "The outline or section of family … is not usable" / "… ist nicht brauchbar" (`messages` 37). The detail in the family editor is English inside the German sentence. When the kernel refuses, the reason given is "encloses nothing".
**Fix:** a code of its own with EN and DE.

### 11. Refused regions that disappear silently (R)
`covered(…).parts` is empty when refused, and these callers do not look at `refused`:
- `simple_outlines` (`🌡️energy-envelope` 643): the floor or ceiling part is missing, so area and heat loss are too small, no issue raised.
- `caps` (`I/🖼️view-linework/🏛️vertical/🦀️.rs` 35): the hatch is missing.

Before, both were drawn or counted wrongly; now they are absent.
**Fix:** push an `EnergyIssue`; for the hatch keep the outline without fill.

### 12. Speed — question F
**Kept:** solids stay separate nodes, so one edit does not rebuild the solids of a storey. The new dependencies are complete: layer types, sweeps (through `wall_depth`), curtain types and the solids as parents (R).

**Lost:**
- `covered` always triangulates (`fills`), also when the caller only wants `contains`. The point tests in `spaces` 209, `ceilings::underside_at` and `energy_envelope` 331 were linear in the corners. They now triangulate every slab for every room or part. Rooms run again on every wall edit of the storey.
- `raise` triangulates again for every layer, before `extrude_loops` does it once more: a slab with 4 layers is triangulated 9 times instead of 4.
- The findings of a storey resolve every slab, ceiling and roof on each run. Any changed solid of the storey now triggers that run, also a window type or a component.
- `noded` (`COV` 209) compares every edge with every other, per round and per boolean. A slab with 100 round openings has about 7,000 edges, so about 25 million pairs per round (I, not timed). One opening on the edge is enough to get there.

gbXML now computes all solids for the notes. It is a one-time export, so acceptable.

**Fix, by effect:** one `Region` node per flat element that solid, plan, quantity, rooms, energy and findings share; until then a cheap `contains` that takes `is_clean` input without triangulating; pass `fills` once per region, not per layer; sort edges in `noded` as `is_clean` does.

### 13. Viewer copies the whole model (R)
`S/👁️viewer/…/🧊️world/🦀️.rs`, `shown`: with one stand-in, all solids with positions and normals are cloned for every scene. In a large model a single faulty slab doubles the geometry in memory.
**Fix:** chain the two maps by reference, as the editor does.

## Minor
14. **Schema:** `I/🛰️.proto` got the field `stand_ins` but neither `PLAN_KIND_STAND_IN` nor the five new diagnostic codes. JSON, GraphQL and TypeScript have them.
15. **Fixture strength (P):** for the 37 models the allowed range is wide: openings up to 23 times, curtain walls 100 times, walls 1.25 times (median). They prove "has a body", not its size. The fixed values cover 105 elements of house, demo and office.
16. **Texts without advice:** `BodyNoLayers`, `OpeningsCleaned` and the older `DegenerateLoop` say what is wrong, not what to do. Values below 0.0005 m² print as "0.000".
17. **One-riser stair:** has no body by nature, now gets the error "could not be built … simplify the outline". The same misfit for a column whose profile family is missing.
18. **Check behind the triangulation:** the limit is 1e-9 times the outline length squared. On 100 by 50 m an opening of 0.9 cm could stay filled unnoticed, on 200 by 200 m one of 2.5 cm. Acceptable: the mistakes seen so far were far larger. Small plates get a small limit, and rounding stays well below it.
19. **SVG:** `stand-in` has a class but no style, so on sheets it is a thin line like any annotation.
20. **3D state:** the stand-in uses `highlighted`, the state of the time-travel draft. The two cannot be told apart. The contract asks for a state of its own.
21. **Caches:** the editor drops the mesh text of stand-ins on every scene (`cache.solids.retain(&inference.element_solids)`) and builds it again; `byte_size` (`🕸️model-graph/🦀️.rs` 535) does not count them.

## Region helper — question B
| Question | Answer |
| --- | --- |
| Can snapping collapse a thin real opening? | Only below 1e-6 m. (R) |
| Does it move authored geometry? | No. Derived corners move up to 1e-6 m per rounding. Clean input skips it. (R) |
| Order of the openings? | Decides which of two corners closer than 1e-6 m wins; no larger effect. (R) |
| Clean input unchanged? | Yes, with arcs and direction; only doubled corners go. (R) |
| Non-zero winding | Right: each ring is united on its own first, whatever its direction. (R) |
| Arcs after resolving | Become chords of 1e-4 m, areas slightly smaller; see 7. |
| Holes that touch | Joined into one ring, then checked by area. (R) |

## Numbers — question G (P)
| Value | Mine | Fixture |
| --- | --- | --- |
| `r-bowtie` area, perimeter | 8.928571 m², 19.234076 m | same |
| `r-bowtie` volume, sloped area | 0.892857 m³, 9.693790 m² | same |
| `w-g-north` = (10 × 2.8 − 3.15) × 0.37 | 9.1945 m³ | same |
| `w-u-south`, `w-u-north` | 8.5581, 8.20845 m³ | same |
| 220 coverage plates, own Shapely run | largest difference 1e-13 m² | |
| all slab and ceiling outline cases with a body | all inside their range | |

In the roof fixture only `r-bowtie` changed; the 1,500 changed lines are formatting. The expected values come from Python references that do not read our meshes. The house values were measured by IfcOpenShell in a file our exporter wrote; my hand calculation from the model agrees.

## Texts — question H
All five new codes have EN and DE with the same placeholders. Unclear or wrong: see 4, 6, 7, 8, 9, 10, 16, 17.

## Edit id index — question I
No defect found.
- **Equality:** on length and all bytes; the digest only selects a bucket. (R)
- **Tree:** own port of the insertion, 300 random runs in one block of buckets: balanced, ordered, repeats found at the right record. (P) The author's reference agrees with its fixture, 10 cases. (P)
- **Order of refusals:** blank, metadata, repeated, payload; as before. (R)
- **Accounting:** every step publishes its receipt before the error is returned; the ceiling is widened by the most the index can request. (R)
- **Release:** phase 10 before hand-over, `close_result` on cancel and fault, `children_empty` and the drop check include it. A reserved but unused page is released too. (R)
- **Backwards reads** of the ledger: right; the nearer end is chosen. (R)

## What I checked for compiling
- Every import and full path of the changed files of the bodies patch resolved through the module tree of the crates, with visibility (P). What the script could not resolve are names the patch did not add.
- Every used crate is a dependency of the crate that uses it; no manifest change is needed (P).
- Undefined names and double names in the changed files: only finding 1 (P).
- Callers of every removed or changed function, literals of `SolidEntry` and `Inputs`, matches on `PlanKind` and `DiagnosticCode` (P, R). All files parse with rustfmt (P).
- Types, borrows and moves of the changed code by reading (R). This does not replace the compiler.
- New tests are registered and their fixture paths are right (P).

## Not checked
- Anything that needs a build: tests, times, memory, the look in the app.
- The Rust triangulation and booleans on real input; I read them and relied on the author's port.
- The 3D skeleton for roofs with holes and the new volume check of pitched roofs beyond reading.
- `history-id-check-live-1223.patch`, `bodies-live-1223.patch` and the measuring tests, beyond a short read.
- MEP and hosted railings in plan.

## Answers

Second version of `bodies-frozen-1223.patch` and `bodies-live-1223.patch`. `S`, `I` and `COV` as above. Still nothing compiled and no Rust test run.

| # | Answer |
| --- | --- |
| 1 | Fixed: the energy envelope no longer imports `region_of`; it reads the shared regions (12). |
| 2 | Fixed: 34 entries. A script over all 2,042 Rust files of the plugin found no other import that collides with a local item of the same kind and no other fixed array of the wrong length. |
| 3 | Fixed: stand-ins are joined to the plan in one place (`ModelInference::with_stand_ins`, `I/🦀️.rs`), whatever the cut does. The shape is the hull of the outline, else a strip along the path, else a box, so a line gets one too. |
| 4 | Fixed: every opening that reaches into the wall is cut as far as it lies inside, all of them united (`opening_frames::reach`, `walls::slabs`); quantities subtract the union once (`walls::removed`). Findings 80 to 83 and 111 say what is cut and what to do. The edit rules still refuse such an opening. |
| 5 | Fixed: no family is excepted in `missing_bodies` any more. Case `empty-window/frame-without-depth`. |
| 6 | Fixed for every row but the last: one rule for all 15 families (`I/🧊️element-solids/🫧️stand-ins`, exhaustive match), with a law over every family. No finite position: finding `body.no-place` alone. Open: sections, elevations, sheets and glTF show no stand-in. |
| 7 | Fixed: the plain area is measured on the same chords. `resolved` is the outline, `reopened` the openings. 54 cases `slab-round/*`, radius 0.1 to 20 m. |
| 8 | Fixed: walls, slabs, ceilings and columns have their solid as parent of the quantity; an empty solid gives no quantity. Totals carry `missing`, the schedule total names it, energy leaves the element out. |
| 9 | Fixed: a refused region gives `body.missing`. `RoofFlatDegenerate` says that nothing is built, is an error and no longer explains a missing body. |
| 10 | Fixed: `FamilyIssueCode::Crossing` and `family.crossing`, EN and DE in the panel and in the family editor. |
| 11 | Energy fixed: `energy.surface-missing`, also when a boolean is refused. Hatches: not changed, the finding is wrong there. The hatch is drawn from the rings of the cut (`region(…SectionCut…)` in `vertical_view`); `caps` only hides lines behind the cut. A refused cap can show such a line, it removes no hatch. |
| 12 | Fixed: new node `Region` per slab, ceiling and roof, resolved and triangulated once, read by solid, attach surface, rooms, plan, quantities, finishes, energy, clashes, structure and findings. Every layer is made from one prism of height 1. `noded` sorts its edges. Law: moving a slab in height recomputes no region. Not timed. |
| 13 | Fixed: both maps are chained by reference. |
| 14 | Fixed: `PLAN_KIND_STAND_IN` and all codes that were missing, the three energy codes included. |
| 15 | Fixed for openings and straight curtain walls: exact closed forms, equal to the committed values where there are any. Walls keep their range for the joins; ramps, hosted railings and sweeps too. |
| 16 | Fixed: advice added to 10 texts. Nothing is reported below 0.001 m², so no message is about 0.000 only. |
| 17 | Fixed: `stair.one-riser`; a missing profile family is named at the element. |
| 18 | Not changed, as you accept it. |
| 19 | Not changed: stand-ins are joined on screen only and never reach a sheet, so the class has nothing to style there. |
| 20 | Fixed: amber and dark stripes as vertex colours; `highlighted` is no longer used. |
| 21 | Fixed: the editor cache keeps stand-ins, `bytes` counts them. |

Also found on the way: the first draft of this version called two functions in `spaces` without passing the regions, which would not have compiled. Two more scripts now compare the argument count of every changed function with its calls, and look for unbound names per function.

## Second review

Of version 2 (107 files) in `~/.frz/combo`, 23 December. By reading and with scripts; nothing was compiled and no Rust test was run. `S`, `I` as above, `E` = `S/✏️editor`. (P) = checked with a script, (R) = read.

**Verdict: yes, it may go to the first compile.** I know of no compile error. S1 makes a committed test fail and takes a minute, so fix it first. S2 and S3 must be fixed before the patch is adopted: without them a stand-in is missing or in the wrong place in the plan, which is requirement 2. S4 is an older kernel error and needs its own decision.

### Findings

**S1. The committed CSV lost its CRLF line ends (test fails).** `S/🧪️tests/🧫️fixtures/💡️inferences/⚠️diagnostics/💥️defects/📤️export/⚠️diagnostics.csv`. The base has 14 CRLF lines, version 2 has 0, in the frozen and the live patch (P). The writer emits `\r\n` (`S/🚪️io/📤️export/📊️csv/🧱️codec/🦀️.rs` 14) and `the_committed_csv_file_is_the_current_export_of_the_defect_house` compares the whole text. Fix: write the file with CRLF. Two JSON fixtures (`roofs-shapes`, `straight-openings`) also went from CRLF to LF; harmless, but it explains most of their changed lines.

**S2. The plan is not redrawn when the stand-ins arrive (requirement 2 not met).** `E/🖥️play-app/🔄️refresh-scope/🦀️.rs` 44, `checked()`. The plan window asks for `Demand::plan`, which has no solids (`I/🕸️model-graph/📡️session/🦀️.rs` 92). Stand-ins come with the solids, that is with the background check. When it ends, `checked()` redraws the schedule and five panels, not the plan. Case: only a plan window is open and a slab has no body. The finding appears, the plan stays empty at that place until something else redraws it. A model with underlays redraws everything and hides the error; an open 3D window can hide it too, since it computes the solids. Fix: add `plan::BODY_KEY` to `checked()`. The layer key keeps that cheap when no stand-in changed.

**S3. A moved stand-in stays at its old place in the plan.** `E/🎭️modes/✏️edit/🪟️windows/🗺️plan/🦀️.rs` 154, `with_stand_ins`. The key holds only the ids of the stand-ins. After an edit the plan is built for the new revision while the inference still holds the old solid. When the new solid is there, revision and ids are the same, so the old layer is kept even after S2 is fixed. Case: move a column without a body by 2 m. `view_key` (`E/🧵️gestures/🧭️session/🦀️.rs` 278) has the same error with the number of stand-ins, so hover outlines and picking can use the old place. Fix: put the outlines, or a hash of them, into both keys. No test covers either key; add one that moves an element without a body.

**S4. Curved walls: facets up to 6.5 mm off the curve in the cases I measured (kernel, older than this patch).** `🧰️framework/🔨️modules/📐️geometry/🕸️mesh/🦀️.rs` 432 (`extrude_between_faces`, `slice_triangle`). The slices follow the arc length of the left face only. If the two faces end at different lengths (oblique joint) and the wall has an opening, a slice of a triangle spans much more on the right face than the tolerance of 0.1 mm allows. See "Curved walls". The path for openings clear of the corners is unchanged by this patch. Fix in the kernel: also slice along the right face, or cut the wall at the ends of the full thickness first. Not a reason to hold this patch.

**S5. Very short oblique walls count a corner twice (minor).** `I/🧊️element-solids/🧱️walls/🦀️.rs` 134, `stretches`. If a layer is shorter than the offset of its oblique ends and both ends lean the same way, the two end wedges overlap. Straight wall, one layer of 0.36 m, both ends at 45 degrees, axis 0.30 m: 0.1296 m² of footprint instead of 0.108 (P). Only when an opening reaches into the corner. `removed` uses the same stretches. Fix: split the slice at all four end coordinates.

### The answers

| # | Result |
| --- | --- |
| 1, 2, 5, 7, 9, 10, 13, 14, 16, 17, 20, 21 | Match the code (R). |
| 3, 6 | The rule covers all 15 families by an exhaustive match, with a law over every family. It holds for 3D. For the plan it holds in the model, not in the window: S2, S3. |
| 4 | Right: overlapping openings are united, the union is subtracted once, only the part inside counts. Exception S5. |
| 8 | Right: an empty solid gives no quantity; totals and schedules name the missing ones. |
| 11 | **The author is right, my finding was wrong.** The hatch comes from the rings of the cut; `caps` only hides lines behind it. |
| 12 | Right. Dependency is outline and openings, or footprint and overhang. The node has no parents, so no cycle. Every reader I found has it as parent. Edits and deletions reach it through `element()`; size and release are covered (R). |
| 15, 18, 19 | Accepted. |

### Will it compile

- 87 changed Rust files parse with rustfmt; both patches reverse-apply to `combo` (P).
- Imports, crate dependencies, double names, undefined names, argument counts of changed functions with all callers, and literals of structs with new fields: no error (P).
- The new variants (`Region`, `Crossing`, `SurfaceMissing`) are in every match I found, and `FamilyIssueCode::ALL` has 10 entries (R).
- Types, borrows and moves by reading only. This does not replace the compiler.

### Stand-ins in counts and exports

- Quantities, schedules, clashes, energy and plan linework never read `stand_ins` (P). IFC writes such an element without a shape and gbXML writes a note.
- Chaining is fine: an id is in only one of the two maps. The order is bodies first, then stand-ins.
- Stripe colours are `[f32; 4]` per group and take the same path as all other colours (R).

### Curved walls (question 4)

I wrote an own exact integration in polar coordinates and ran all 250 models (P).

- I get the same 20 models over the limit with the author's grid. **All 20 are errors of the checker, not only 6.** With grids of 40 and 80 extrapolated, the bodies agree with my integration to 4e-7 m³ in these 20 and to 9e-6 m³ in all 250.
- Quantities: worst difference 8.6e-4 m³, or 0.013 %.
- But the checker subdivides evenly, which the Rust does not. With the slicing of the kernel ported, 51 of 250 differ by more than 2e-3 m³, 19 by more than 5e-3, the worst by 0.044 m³ (0.56 %, one opening, `curved1` number 21). That is S4.
- The three curved walls of the shipped house are off by at most 1.2e-4, inside the test limit of 1e-3.

### Underlay in presence and previews (question 5)

- `stamped`, `shown` and `over` treat `underlay` like `marks` and `running`; the merge is right in every order (R).
- Both commands declare `[WindowTransient, Presence]` like all other arm commands. Presence carries no preview, so other authors do not see a drag; that is so for every tool.
- The new test covers all orders, a tool change and both codecs. It calls `shown` only on a preview without marks.
- Rest of the editor: `Preview::is_empty` includes the underlay, redraw and publication compare the whole preview, Escape and tool change clear it whole. The places that read only `marks` draw marks. I found no place that forgets the underlay.

### Not checked

Anything that needs a build; the look of the stripes; times of the new node; the Rust booleans on real input. The new Python reference and the 377 outline cases were only skimmed this time.

## Answers to the second review

Third version of both patches. Still nothing compiled and no Rust test run. Numbers from the Python port, which now also ports the slicing of `extrude_between_faces`.

| # | Answer |
| --- | --- |
| S1 | Fixed, also for the two JSON fixtures. Cause: my edit script read files with newline translation; it keeps the line ends now. After `git apply` in a clone: 114 files, none with other line ends or another end of file than `~/.frz/bim`; the CSV has 14 of 14 CRLF. |
| S2 | Fixed: `checked()` names the plan and the schedule, the table names both. The 3D window needs no entry, it asks for the solids while it renders. Law: `a_stand_in_the_checks_find_is_drawn_in_an_open_plan_without_any_other_change`. |
| S3 | Fixed: both keys hold a digest of the elements, storeys and all points of the drawn outlines (`plan_linework::stand_ins::digest`). One test per key: appears, moved, halved, repaired. The viewer key needs none: its plan layer asks for the solids of its revision when it is built. |
| S4 | Fixed in the plugin, about 60 lines in `I/🧊️element-solids/🧱️walls/🦀️.rs`, no framework change. A curved wall with slanted ends is built from stretches with the same ends on both faces, so the slices of the kernel fit both; the faces between two stretches and needles at the tips are removed. A wall whose opening reaches into the corner keeps those inner faces, as before. |
| S5 | Fixed: `stretches` divides at all four ends and where the end cuts meet. A slice whose ends cross without any opening was wrong too and takes the same path. |

| 50 curved walls per count, 0 to 5 openings | Before | Now |
| --- | --- | --- |
| Farthest edge from the curve | 15.5 mm | 0.100 mm |
| Largest error of the body | 0.044 m³ | 0.00022 m³ |
| Not closed | 0 | 0 |

Short walls with slanted ends, 200 per count: up to 47 of 200 wrong before, by up to 0.63 m³; now 0, worst 4e-16 m³. Straight, turned and mitred walls, 200 per count: 0 wrong.

**No committed expected value changes.** The curved walls of the shipped house move within the test range:

| Wall | Before | Now | Shapely |
| --- | --- | --- | --- |
| `w-b-bay` | 3.340399 | 3.340228 | 3.340437 |
| `w-g-bay` | 1.998757 | 1.998873 | 1.998997 |
| `w-u-bay` | 1.870319 | 1.870403 | 1.870518 |

IFC writes these walls from the plan outline, not from the mesh. An attached curved wall with slanted ends would get another mesh there; no committed file has one.

The plan join moved from `inferences` to `plan-linework`: 260,051 and 225,796 bytes in the clone.

**Order.** `~/.frz/bim` changed again between 11:48 and 11:54 (area picking in plan). Since then `2-underlays-frozen-1223.patch` fails in one file, `E/🎭️modes/✏️edit/🪟️windows/🗺️plan/🧪️tests/🔬️unit/🦀️.rs`: its new test expects the old end of the file. In the clone I left that file out of 2 and added its lines by hand; everything else, 1 to 6, 8, hole-exact, bodies, history-id-check and the new 7, applies in this order. My test in that file sits near the top, so the bodies patch applies before and after 2 is rebased. The clone is deleted.
