# Fix round 3b: house.svg strokes and thermal transmittance

`$S` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`. No Rust build was run. Scripts (kept here): `fix3b-svg-diff.py` (stroke coverage old against new svg), `fix3b-uvalues.py` (independent area-weighted U-values; runs the python energy oracle model with the workspace python `.cache/b/d/m/python/environments/workspace-3b97251b6599d245/bin/python`).

## A. `$S/🧪️tests/🧫️fixtures/🚪️svg/🏠️house/🏠️house.svg`

### Evidence
- The sheet is the "IFC House" (`🧫️fixtures/🏗️ifc/🏠️house` snapshot: `w-south`, `w-first-south`, scale 1:100, ground y=99.428, first storey top y=69.428, roof storey y=41.428, wall x 29.5..109.5).
- Coverage test (`fix3b-svg-diff.py`, every old non-region stroke sampled at 21 points against all new strokes plus region outlines, 0.02 mm tolerance): plans, section A east/west elevation lose nothing. Only 11 strokes are not covered, all in `v-elevation-south` and `v-elevation-north`, all on `w-first-south` and `w-south`:
  - south `w-first-south`: `(29.5,41.428)-(60.5,69.428)`, `(29.5,41.428)-(60.5,48.428)`, `(29.5,41.428)-(78.5,48.428)`, `(78.5,48.428)-(109.5,69.428)`, `(78.5,48.428)-(109.5,41.428)`
  - south `w-south`: `(85,99.428)-(55.5,78.428)`, `(85,99.428)-(55.5,90.428)`, `(85,99.428)-(43.5,90.428)`, `(85,78.428)-(55.5,78.428)`
  - north `w-first-south`: `(69.5,55.88)-(49.5,69.428)`, `(69.5,45.944)-(49.5,41.428)`
  (the review's 13 come from comparing `d` strings; two are fragments of the same fans.)
- Mapping to the model: `w-first-south` is the 8 m wall on `st-first` (y 41.428..69.428) with the double door `o-door-2` (offset 4, width 1.8: x 60.5..78.5, head at y 48.428). The old strokes run from the wall corners `(29.5,41.428)` and `(109.5,41.428)` to the door head corners `(60.5,48.428)`, `(78.5,48.428)` and foot corners: they are the **triangulation fan of the planar front face** (wall face with a door hole). `w-south` is the same pattern: face 26.5..109.5 x 69.428..99.428 with the window `o-win-1` (43.5..55.5 x 78.428..90.428) and door `o-door-1` (85..94): old diagonals from door corner `(85,99.428)` to the window corners.
- The old file draws these diagonals as `line projection edge`; all other wall edges (outline, door, window, reveals) are present in the new file. The new elevation south shows for `w-first-south` exactly the outline and the door head, for `w-south` outline, door and window rectangles. No diagonal across a planar face remains in any view except roof slopes (`r-1`, `sl-balcony`) which are real and present in old and new (non-axis-aligned stroke counts per view: roof/balcony unchanged, `w-*` diagonals 10 -> 0).
- Zero-length strokes (`M x y L x y`): all 43 old and 62 new are `line projection edge` in section/elevation views (plans have none). New ones are also near-zero like `M 26.501 99.428 L 26.5 99.428`.

### Responsible change
- Feature edges are only silhouettes and creases >= 30 degrees (`is_feature`, `🧬️schema/💡️inferences/🖼️view-linework/👁️hidden-lines/🦀️.rs:149`); an edge between two coplanar front triangles is not a feature edge. The old output (blessed 14 Oct, commit 0c3e78944afc, before the 18/19 Oct and 26 Nov rewrites of hidden-lines and the mesh modules) drew the full triangle fan, so it contained artefacts of the old mesh/edge classification. The hidden-lines code between then and now changed `INSET`, `unique_strokes`, depth test, `faces`; none of it adds feature edges for coplanar triangles. I could not isolate the single commit without a build; the evidence that the new output is geometrically right does not depend on it.
- Zero-length strokes: `unique_strokes` (`hidden-lines/🦀️.rs:366`) emitted any remnant `first < last` in WELD units (1 micrometre of model!), and `pieces` accepts pieces down to `MIN_PIECE` = 1e-5 m, while the SVG path snap is 1 micrometre of paper (`✒️path/🦀️.rs:27`), i.e. 1e-4 m at 1:100. So remnants of 1e-6..5e-5 m round to `M x y L x y`. De-duplication creates more remnants than before (43 -> 62).

### Verdict
New output correct for the 11 missing strokes (face triangulation diagonals, not edges). The zero-length strokes are a defect, now fixed.

### Fix
- `hidden-lines/🦀️.rs` `unique_strokes`: drops input pieces and remnants shorter than `MIN_PIECE` (`((hi - lo) as f64) * WELD < MIN_PIECE`, `emit` requires `>= MIN_PIECE`; closure params typed `i64`).
- `🏛️vertical/🦀️.rs`: `floor_of(scale)` = `scale * 1e-5` m (10 micrometres of paper); `stroke` takes `floor` and drops segments (after crop clipping) shorter than it, so no stroke can snap to a point or sub-pixel dot at any scale.
- Test `a_remnant_shorter_than_a_piece_is_not_a_stroke` and `no_stroke_of_a_view_is_shorter_than_ten_micrometres_of_paper` in `🖼️view-linework/🧪️tests/🔬️unit/🦀️.rs` (first one hand-built edges: a 4e-7 m remnant and a 1e-9 m edge produce one stroke).

## B. Thermal transmittance

### Evidence (independent recomputation)
Method: `fix3b-uvalues.py` takes the python energy oracle (shapely rooms, `contains` sampling, ISO 6946 with Rsi up 0.10 / horizontal 0.13 / down 0.17, Rse 0.04, ground 0, room = Rsi of the flow) and attaches every floor/ceiling part to its holder (slab of max thickness at the probe point, else roof), then area-weights per holder as `🏗️ifc/🔥️energy/🦀️.rs` `opaque` does.

| holder (energy house) | old committed | new committed | oracle, holes ignored | oracle, holes respected |
|---|---|---|---|---|
| sl-g (`#1930`) | 0.795110836 | 0.795014289 | **0.795014289** | 0.795110836 |
| sl-u (`#1956`) | 0.794767648 | 0.794493012 | **0.794493011** | 0.794767648 |
| sl-a (`#1881`) | 0.169031793 | 0.169068596 | **0.169031793** | 0.169031793 |
| sl-b (`#1904`) | 0.264619835 | 0.264619835 | 0.264619835 | |

- sl-g and sl-u: old = parts inside a stair hole got no construction (`u_value None`, excluded from the weighted mean). New = those parts get the slab's construction (fallback `covered_by`), which is physically right: the ceiling part under a stair opening is bounded by the slab edge, the oracle (hole-agnostic) gives exactly the new values. **New correct.**
- sl-a: the new value 0.169068596 is **wrong**. 0.169068596 is reproduced by adding the 1.44 m2 bay ceiling of `sp-u3` with flow up, exterior far side (U 0.172760755) to sl-a (computed 0.169068607). Cause: `covered_by` (fix2-model, `🌡️energy-envelope/🦀️.rs:346`) chose any slab of the storey whose cover intersects the part by more than 1e-4 m2. The part of the bay ceiling includes a strip inside the wall line (x 9.85..10) which overlaps `sl-a`, although the probe point lies in the bay beyond x=10 under `rf-bay`. The ceiling of the bay therefore got the attic timber floor construction instead of the flat roof `rf-bay`. The same defect is visible in the committed gbxml house: `sp-u3_c2` U 0.172760755 (fix3b-io called it "roof"; it is the timber slab; flat roof `rt-flat` up/exterior is 1/(0.01/0.17+0.2/0.035+0.18/0.13+0.14) = 0.137030).
- Office roof `0.138196169`: office `rf-main` (storey `st-r`, above the top floor `st-3`), `rt-flat` layers gravel 0.05/0.7, membrane 0.01/0.17, insulation 0.24/0.035, concrete 0.25/2.3: R = 7.0960906, U = 1/(0.10 + 7.0960906 + 0.04) = 0.1381961689 for every ceiling (up, exterior). **New correct.** The old export wrote none because the roof lookup only tried roofs of the room's own storey (never the storey above), so ceilings under a roof on the next storey had no construction. Shown nowhere else changes: IFC 2x3 has no derived roof property (code gate `Holder::Roof(_) if x.schema() == Schema::Ifc4`), checked: no `Pset_RoofCommon.ThermalTransmittance` in any 2x3 fixture, `energy-2x3.ifc` has only the authored `rf-main`.

### Fix
- `🌡️energy-envelope/🦀️.rs` `covered_by(snapshot, storey, outline, at)`: only slabs whose boundary contains the probe point `at` (point inside the slab but in a hole) qualify; a point outside every slab boundary (bay) has no slab and falls through to the roof of the storey above (`roof_layers(above)`), then the roof of the own storey. Two call sites updated.
- The python oracle `🧪️tests/🌡️infer-bim-1-energy/🐍️.py` `horizontal_groups` did not know roofs on the storey above; now `roof_layers(other_storey)` before the own storey (Rust and oracle agree; `check` on all three cases: oracle agrees).

### Expected after the fix (not built)
- `energy-4.ifc`, `energy-2x3.ifc`: sl-g 0.795014289, sl-u 0.794493012, sl-a back to 0.169031793 (the old value), sl-b unchanged.
- `🏢️ifc4/🏡️example-house`: slabs sl-g/sl-u/sl-a like above; `rf-bay` (no authored property) gets a derived `Pset_RoofCommon.ThermalTransmittance` 0.137030 (+ template relation, DerivedRows entry).
- gbxml house: `sp-u3_c2` should reference the flat roof (U 0.137030 with the `rt-flat` layers), not the timber slab.
- Office: unchanged by the fix (0.138196169 stays).

## Files changed
- `$S/🧬️schema/💡️inferences/🖼️view-linework/👁️hidden-lines/🦀️.rs`
- `$S/🧬️schema/💡️inferences/🖼️view-linework/🏛️vertical/🦀️.rs`
- `$S/🧬️schema/💡️inferences/🖼️view-linework/🧪️tests/🔬️unit/🦀️.rs`
- `$S/🧬️schema/💡️inferences/🌡️energy-envelope/🦀️.rs`
- `$S/🧪️tests/🌡️infer-bim-1-energy/🐍️.py`
- created in the ticket folder: `fix3b-svg-diff.py`, `fix3b-uvalues.py`, this report.

## Needs another bless / table regeneration (after the cycle that builds these edits)
- `$S/🧪️tests/🧫️fixtures/🚪️svg/🏠️house/🏠️house.svg` (fewer strokes, no zero-length) and then its measure table `🚪️svg/🏠️house/🔬️measure/🔣️.json` (fix3b-io regenerated it from the pre-fix svg; `lines` of the section/elevation views will drop slightly again). Same for any other committed svg with section/elevation views: `🚪️svg/🪧️notated`, `🚪️svg/🧩️components`, sheets `A-101.svg`, `A-901.svg`, `A-902.svg`, `sheets.pdf` if they contain vertical views (check the drift tests).
- `🏗️ifc/🔥️energy/energy-4.ifc`, `energy-2x3.ifc` (sl-a reverts) and `🔬️measure/energy-4.json`, `energy-2x3.json` (fix3b-io wrote the wrong 0.169068596 into them: regenerate after bless).
- `🏢️ifc4/🏡️example-house/🏡️example-house.ifc` and its measure table (rf-bay derived U, slab values); `🏢️ifc4/🏢️example-office` unchanged by this fix.
- `🌿️gbxml/🏠️house` output and its measure table (`sp-u3_c2`).
- Not affected: the other ifc/ifc4 fixtures (no slab or roof derived rows).

## Unverified
- No Rust build: the three Rust edits and two tests are read-checked only (closure parameter types in `emit` were annotated explicitly).
- The exact commit that stopped the triangle-fan diagonals was not isolated; evidence is geometric (coplanar faces) plus the unchanged `is_feature`.
- `covered_by` with `at` assumes the probe point lies inside the slab boundary for a stair hole; a part wholly inside a hole still has no data (unchanged).
- Whether the tiny floor `10 micrometres of paper` removes any real stroke of the committed sheets: expected not (all sampled drops are rounding remnants), verify with the next svg bless diff.
