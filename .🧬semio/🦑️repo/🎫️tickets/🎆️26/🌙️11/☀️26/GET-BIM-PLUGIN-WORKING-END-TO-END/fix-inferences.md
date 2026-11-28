# Fix round: inferences group (schema inferences, geometry, quantities, schedules)

No Rust build was run (brief). Every Rust edit is read-checked against the types it touches. Python oracle `infer-bim-1-solids-rest` was rerun: `check: ok` on all 9 cases.
`$S` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `$I` = `$S/🧬️schema/💡️inferences`.

## incremental-tests
| Failure | Cause | Fix | Files |
|---|---|---|---|
| curtain-layout `missing field phase` (7 tests) | `CurtainWall.phase: Phase` is required by the schema (like `Wall.phase`); the test's hand-built JSON lacked it | fixture fixed (`"phase": "New"`); decoder untouched | `$I/🪞️curtain-layout/🧪️tests/🔬️unit/🦀️.rs` |
| dirty `unknown entry variant deleted` | the test helper wrote lower-case flat entries; `Entry` is `#[value(tag = "entry", content = "value")]` with variants `Created/Deleted/Replaced/Patched` | helper writes `{"entry": "Created"/"Replaced"/"Deleted", "value": row}` | `$I/🕸️model-graph/🎯️dirty/🧪️tests/🔬️unit/🦀️.rs` |
| `no entry found for key` at :306/:321/:366 (3 ceiling incremental tests) | tests index `spaces["s-1"]`, the committed IFC house names the space `sp-1` | `sp-1` | `$I/🕸️model-graph/🧪️tests/📈️incremental/🦀️.rs` |
| `the house exercises every kind` (20 vs 36) | the IFC house has no curtain layout, family, component, mep, ramp, annotation, zone, sheet, probe, clash set, rule, envelope, surface node | new `exhaustive()` in the test: the energy house (`🏗️ifc/🔥️energy`) plus a clash set, a rule, a wall standing on a slab and a curtain wall, built as JSON; only this test uses it (the others keep `full()`) | `$I/🕸️model-graph/🧪️tests/🔬️unit/🦀️.rs` |

Not verified without a build: that the energy house + additions yields all 36 kinds (derived by reading `plan::build` per kind). If it reports 35, the missing kind is the one to add to `exhaustive()`.

## plan-linework
`equivalent_width(10, 4*sqrt(10))`: the discriminant of an exact square is rounding noise (~3e-14), its square root 1.7e-7 is the error. Discriminants within 64 eps of zero (relative to perimeter squared) are now zero. File: `$I/⚖️rule-results/🦀️.rs`.

## wall-geometry
- **beam b-arc-incline volume**: reproduced the Rust mesh in Python (`scratchpad/sim.py`, same stations): N=97 stations gives 0.0369066072, exactly the Rust value; oracle 0.0370167 = area x slant length is the limit. The error is first order in the station spacing: the tilted section makes every side quad of an inclined arc skew, and one fixed quad diagonal biases the volume. Alternating the diagonal gives 0.0370163 (error 4e-7, tolerance 2e-6). Fix in the framework: `sweep_profile_ramped` alternates the diagonal when `sine != 0` (flat sweeps and straight inclined beams, whose quads are planar, are unchanged). File: `🧰️framework/🔨️modules/📐️geometry/🕸️mesh/🦀️.rs`. Bounds of that beam were not checked (the test stops at the volume).
- **plan-kit planar count 18 vs 7**: the `beams-profiles` case holds 8 columns (joins) and the oracle table listed only beams (`CASES["beams-profiles"] = "beams"`), while the subject lists every solid. Oracle mapping changed to `"frame"`, table regenerated with the oracle's own `write` (fixture `beams-profiles` +160 lines, the 8 column rows; other fixtures byte-identical after restoring their line endings and the `meshes` members). `assert_matches_oracle` no longer forces every row to the family under test (each row is checked against its own `family`; at least one row of the family under test is required). `is_curved` now reports beams with an arc axis (oracle: `curved: true`; before, 3 arc beams leaked into the planar projection). Files: `$S/🧪️tests/📦️infer-bim-1-solids-rest/🐍️.py`, `$S/🧪️tests/🧫️fixtures/💡️inferences/🧊️element-solids/➖️beams-profiles/🔣️.json`, `$I/🧊️element-solids/📐️plan-kit/🦀️.rs`.
- **railings r-panel infill area**: the infill inset used the x-extent of the flattened circle of the round post (39 chords, odd, so the extent is 0.0599 instead of 0.06, an area error 1.9e-4 against tolerance 1e-4). The inset now uses the diameter of a `Circle` post profile. File: `$I/🧊️element-solids/🛤️railings/🦀️.rs`.
- **roofs r-gable surface_area**: `quantities::upward_area` summed the plan projection of the upward faces, so a pitched roof had its plan area. It now sums the true triangle area of faces with normal z > 0. Same fix serves the ramp walking surface (below). File: `$I/🧮️quantities/🦀️.rs`.

## wall-layout clash-sets
- first/second: the result always put the pair in id order, so A=[duct], B=[beam] reported (beam, duct). Now a pair picked from both sides is reported in id order (module doc), every other pair with its side A element first; `storey` is the storey of the reported first element.
- `tested` counted only the pairs that survived the box sweep (1). It now counts every pair that is neither an element against itself, a host with its hosted element nor a pair counted twice (closed form from the sizes of A, B, A∩B and the hosting relations), independent of the acceleration structure; the unit test's 2 is wall/other and window/other.
File: `$I/🧨️clash-sets/🦀️.rs`.

## tests-3
- **quantities ramp (`two flat landings and one sloped flight: 12`)**: `upward_area` fix above.
- **quantities oracle table (`sp-hall.finishes`, `sp-round.finishes`)**: the quantity oracle knows closed forms only (finishes `[]`); the finish areas of spaces belong to the finishes oracle (own table, passes). The projection `table_json` clears `finishes` of the elements before summarising. File: `$S/🚪️io/📝️text/💡️inferences/🧮️quantities/🦀️.rs`.
- **spaces (two tests, 7 disagreements)**: the oracle table has `ceiling` (lowest hung ceiling id), the Rust projection omitted it. Added. File: `$S/🚪️io/📝️text/💡️inferences/🏠️spaces/🦀️.rs`.
- **schedules graph (two)**: dependency hashes chain the parents' hashes (no value cutoff), so any input a node reads that it does not need cascades. (1) the `Cut` node hashed the whole opening incl. name and phase (the frame node anonymises); `Cut` now uses `opening.anonymous()`, so renaming a door only reaches the schedules that list it. File: `$I/🕸️model-graph/🧮️compute/🦀️.rs`. (2) the quantity test edited `w-south`, which now hosts a window and a door in the committed house, so all 7 schedules are legitimately fed; the test edits `w-west` (no openings), rows `West`. File: `$I/📋️schedules/🧪️tests/🕸️graph/🦀️.rs`.
- **schedules table (two)**: preset door/window/envelope sorted by the storey name; the house storeys are Ground and First, so `First` sorted before `Ground` (the oracle sorts texts naturally, so the preset was wrong, not the oracle). Presets now sort by `Level`, then `Name` ("ground first"). File: `$I/📸️snapshot/📋️schedule-kit/🦀️.rs`.
- **zones (`diagnostics` recomputed on scheme creation)**: the reference view of the model diagnostics counted every scheme id (duplicate-id check). A scheme id now enters the view only when it duplicates another id or a property/classification is attached to it. File: `$I/⚠️diagnostics/🔗️references/🦀️.rs`.

## tests-5
`render/envelope` `the_scale_is_monotone...`: the Coolwarm ramp is 59..244 in red and falls back to 180 at the hot end (and the committed end colour `[0xb4,0x04,0x26]` is asserted by another test), so `reds[10] < reds[20]` could not hold. The assertion now states what is true: red climbs strictly through the cold half, blue falls end to end, cold end blue-dominated and hot end red-dominated. File: `$S/🖌️render/🌡️envelope/🧪️tests/🔬️unit/🦀️.rs`.

## Files created / updated / removed
Created: none (scratch simulation in the session scratchpad only). Removed: none.
Updated: the files named above, plus the generated `beams-profiles` fixture.

## Bless list
Meshes changed (alternating quad diagonal on inclined sweeps, circle-post infill inset), so committed exports containing inclined arc/ramped sweeps or panel/glass railings with round posts may drift: rerun the cycle and bless what drifts if the new output is right (watch glTF/SVG/projection exports that contain rails, beams, ramps with ramped sweeps). No test of this group is itself a bless candidate.

## Could not resolve / risks
- `exhaustive()` kind coverage and the b-arc-incline bounds are unverified without a build.
- The other `quantities` upward-area caller is the ramp quantity; its table in the `infer-ramps` oracle is expected to agree (oracle passes), the Rust side is not run.
- The sqlite/other adapters that call the changed `table_json` (spaces, quantities) now match the oracle by construction.
