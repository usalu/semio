# Fix round 3b: io exports (cycle 64 failures)

Base `A` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`. No Rust build was run. Python oracles ran locally through `uv run --python 3.12 --with ifcopenshell==0.8.4.post1 --with pytest,numpy,shapely,lxml,referencing,jsonschema,pypdf,networkx,sympy,scipy` (Python 3.12 is needed: the oracles call `Path.write_text(newline=)`; `repo test-file` ran the svg oracle on a remote worker). The gltf oracle ran with the repo bun.

## 1. svg projection `v-elevation-east.lines` (tests-5)
- Cause: stale oracle table `A/🧪️tests/🧫️fixtures/🚪️svg/🏠️house/🔬️measure/🔣️.json`, measured from the old committed svg. Commit 7cfd33e7b906 added `unique_strokes` to hidden-line removal (each interval drawn once), which roughly halves section/elevation projection lines (east 2395 to 1196, west 1862 to 150, section-a 1630 to 804, ...). Not an implementation defect: regions, texts, plans and the oracle's own audit of the file against the model are unchanged and pass.
- Fix: ran `🎨️export-bim-1-svg/🐍️.py write` on the three svg cases. Only the house table changed (`lines`, `styles.projection`, `lineLength.projection` of the two sections and four elevations). notated and components tables were already equal.
- Unverified: the Rust `to_json()` pocheArea and lineLength values of the six changed views were not compared (no build); `lines` east=1196 matches the earlier `fix-exports.md` subject value.

## 2. ifc4 `example-office: counts` (viewer --test ifc4)
- Left is the oracle table, right the subject: `IfcRelDefinesByTemplate` 6 (table) against 7 (subject).
- Cause: stale table. The re-blessed `🏢️ifc4/🏢️example-office/🏢️example-office.ifc` now carries one more `IfcPropertySet 'Pset_RoofCommon'` (+ its `IfcRelDefinesByProperties` and one `IfcRelDefinesByTemplate`) with `ThermalTransmittance 0.138196169` and `DerivedRows = Pset_RoofCommon.ThermalTransmittance`: the roof now exports the derived U-value row against the `pt-roof` template (the same derived-property source change as the energy U-values below). The same diff shows a changed triangulation diagonal of one box (`IFCTRIANGULATEDFACESET`), which moves `bm-3-incline-E3-F4` volume in the 12th digit (1.191313626384 to ...385). Both are correct; IfcOpenShell `validate` with EXPRESS rules accepts the file.
- Fix: `🏢️export-bim-1-ifc4/🐍️.py write ... example-office`. Check run over all ifc4 cases: only example-office differed; example-house table is current (agrees).

## 3. plan_kit `exactly the planar elements are listed` (wall-geometry)
- Cause (implementation): `is_curved` in `A/🧬️schema/💡️inferences/🧊️element-solids/📐️plan-kit/🦀️.rs` (Projection region) ignored railings, so `planar_projection_json` listed the railings the oracle marks curved (`r-glass`, `r-panel`, `r-balusters-glass`): 10 against 7 in `🛤️railings-posts`. The oracle (`🧪️tests/📦️infer-bim-1-solids-rest/🐍️.py:779-806`) is curved when the rail profile has arcs, or, when posts stand (`height - rail depth > 1e-9`), when post or baluster profiles have arcs.
- Fix: added the railing branch to `is_curved` with exactly that rule (`bulged_profile` of rail, `stands && (post or baluster bulged)`). The last assertion of the test (curved-ness agrees with the oracle) is satisfied by the same branch.

## 4. wall_sweeps `bless_the_wall_depth_meshes` NotFound
- Cause: `A/🧬️schema/💡️inferences/🧊️element-solids/🧷️wall-sweeps/🧪️tests/🔬️unit/🦀️.rs:220` joined `CARGO_MANIFEST_DIR` with `../../../../../🧫️fixtures/...`, missing the `🧪️tests` folder the read side (`ATTIC_MESHES`) has; the fixture lives at `A/🧪️tests/🧫️fixtures/💡️inferences/🧗️wall-depth/🏠️attic/🧊️meshes/🔣️.json` (path length well below 256).
- Fix: the writer now uses `fixture_path!("../../../../../🧪️tests/🧫️fixtures/...")` (same relative string as the reader, import `fixture_path` added). Without `BIM_BLESS` the test returns early and passes.

## Oracle runs (all `check` agree after regeneration)
| oracle | result |
| --- | --- |
| svg (house, notated, components) | house table regenerated, now agrees |
| ifc4 (all cases) | example-office regenerated, rest agree |
| ifc 2x3 (`🏗️export-bim-1-ifc`, all cases) | agrees, no regeneration |
| ifc-energy (energy-2x3, energy-4) | tables regenerated |
| gbxml (stack, box, zoning, house) | house regenerated |
| energy export (`🔋️`) | agrees |
| energy infer (`🌡️`), sheets infer (`📄️`) | agree |
| sheets svg, sheets pdf, bcf | agree (files re-blessed, tables unchanged) |
| gltf (three, house, components) | agrees (bun, `check`) |

## Tables regenerated
- `🚪️svg/🏠️house/🔬️measure/🔣️.json`: elevation/section projection lines halved by `unique_strokes` (7cfd33e7b906).
- `🏢️ifc4/🏢️example-office/🔬️measure/🔣️.json`: derived roof U-value pset (+1 RelDefinesByTemplate), one triangulation volume digit.
- `🏗️ifc/🔥️energy/🔬️measure/energy-4.json` and `energy-2x3.json`: three ThermalTransmittance values shifted in the 4th digit (e.g. 0.169031793 to 0.169068596) because the re-blessed `.ifc` files carry the new derived U-values; the oracle accepts both files.
- `🌿️gbxml/🏠️house/🔬️measure/🔣️.json`: `sp-g3_f1`, `sp-u1_f1` (interior floors) and `sp-u3_c2` (roof) now reference real constructions (U 0.749569347 and 0.172760755 with layers) instead of "Unspecified construction"; the gbxml XSD and oracle audit pass.

## Files changed
- `A/🧬️schema/💡️inferences/🧊️element-solids/📐️plan-kit/🦀️.rs`
- `A/🧬️schema/💡️inferences/🧊️element-solids/🧷️wall-sweeps/🧪️tests/🔬️unit/🦀️.rs`
- tables (all under `A/🧪️tests/🧫️fixtures/`): `🚪️svg/🏠️house/🔬️measure/🔣️.json`, `🏢️ifc4/🏢️example-office/🔬️measure/🔣️.json`, `🏗️ifc/🔥️energy/🔬️measure/energy-4.json`, `🏗️ifc/🔥️energy/🔬️measure/energy-2x3.json`, `🌿️gbxml/🏠️house/🔬️measure/🔣️.json`
- the gbxml and ifc-energy `write` runs also rewrote the `🌿️gbxml/{🏠️box,🏘️zoning,🧱️stack}` tables with identical content.

## Files needing another bless
None: no oracle rejected a re-blessed file. The wall-depth attic meshes json (`🧊️meshes/🔣️.json`) is only rewritten by the now-working bless writer; run the bless test once to confirm or refresh it (the non-bless test `the_committed_attic_meshes_are_the_inferred_ones` passed in cycle 64).

## Unverified
- No Rust compile: the `is_curved` railing branch and the `fixture_path!` use are checked by reading only (`Railing.baluster: Option<Baluster{profile,spacing}>`, `extents_of`, `bulged_profile` all in scope in plan-kit; `fixture_path` exported by `semio_framework_test_fixtures`).
- Rust-side numbers of the svg house report (poche area, line lengths) and the example-office report beyond the one differing count were not compared with the regenerated tables.
