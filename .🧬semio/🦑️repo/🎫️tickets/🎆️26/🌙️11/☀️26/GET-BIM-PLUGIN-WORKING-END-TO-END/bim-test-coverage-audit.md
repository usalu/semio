# BIM Plugin Test Coverage Audit (2026-12-07)

Read-only audit; no builds or tests were run.

**Scope note:** `S` below is the BIM subset root, `/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`. Every path in the tables is relative to `S`. "Scen" is Gherkin scenario count, and "unit" is Rust unit-test count (`#[test]` or `#[async_test]`).

## 1. Modeling tools (editor gestures)

| Tool / feature | Source | Tests (suite) | Third-party oracle | Status |
|---|---|---|---|---|
| Wall chain, wall-arc | `✏️editor/🧵️gestures/🧱️chain` | unit 10; latency; modify-bim-1 (splits) | shapely (modify) | partial |
| Split, reshape, sweep | `✏️editor/🧵️gestures/🔪️split`, `✂️reshape`, `🧷️sweep` | unit 7 (sweep), latency | shapely (modify) | partial |
| Slab, slab-walls, ceiling, ceiling-space | `✏️editor/🧵️gestures/🧩️area`, `✏️editor/🧩️entities/🔲️ceilings` | latency, unit; infer-bim-1-ceilings (1 scen) | shapely | partial |
| Roof | none (no gesture folder; `RoofType` in schema only) | latency only | none | NONE |
| Door, window, opening | `✏️editor/🧵️gestures/🪟️opening`; `🧬️schema/💡️inferences/🪟️opening-frames` | unit 8; infer-bim-1-opening-frames (2 scen); export-ifc4 | shapely (frames) | partial |
| Column, beam, railing, grid | `🧬️schema/🧬️mutations/🏛️create-column`; `🧬️schema/💡️inferences/🪞️curtain-layout` | latency only | none | NONE |
| Curtain wall, grid, cell | `🧬️schema/💡️inferences/🪞️curtain-layout`; mutations `🏨️create-curtain-panel-override` | latency only; set-curtain-panel-override fixtures | none | NONE (differential) |
| Stair runs | `🧬️schema/💡️inferences/🪜️stair-runs` | infer-bim-1-stair-runs (1 scen) | shapely | thin |
| Ramps | `🧬️schema/💡️inferences/🛝️ramp-runs`; `✏️editor/🧩️entities/🛝️ramps` | infer-bim-1-ramps (1 scen); export-ifc ramps | shapely, ifcopenshell | thin |
| Component place, frame, turns | `✏️editor/🧵️gestures/🪑️place`, `🏗️frame`; `🧬️schema/💡️inferences/🪑️components` | gestures-bim-1 (3 scen, numpy); infer-bim-1-components (1 scen); unit place 5 | numpy, shapely | covered, thin |
| Families | `🧬️schema/💡️inferences/🧬️families` | infer-bim-1-families (2 scen) | numpy | thin |
| Space, zone | `🧬️schema/💡️inferences/🏠️spaces`, `🏘️zones` | infer-bim-1-spaces (2), infer-bim-1-zones (1), export-bim-1-zoning (1) | shapely, ifcopenshell | covered, thin |
| Select, move, rotate, copy, mirror, array, offset, trim, extend, align | `✏️editor/🧵️gestures/🎯️select`, `🚚️transform`, `👯️duplicate` | unit (gesture unit suite, 203 tests); modify-bim-1 (8 exhaustive); mutate-model-1-any (3, exhaustive/long); latency | shapely, jsonpatch | partial (exhaustive level only) |
| Snap | `✏️editor/🧵️gestures/🧲️snap` | unit 7 (pulled in via mirror module); latency | none | partial |
| Typed keyboard, cursor, route | `✏️editor/🧵️gestures/⌨️typed`, `🌀️route` | gestures-bim-1 (typed-point, cursor-point, route-length; numpy); unit | numpy | covered (exhaustive level) |
| Annotations (dimension, tag, text-note, leader, measure) | `✏️editor/🧵️gestures/📏️annotate`; `🧬️schema/💡️inferences/🧪️…` (annotation-layout) | infer-bim-1-annotations (1 scen); latency | shapely | thin |
| Viewports, sheets | `✏️editor/🧵️gestures/🖼️viewports`; `🧬️schema/💡️inferences/📄️sheet-layout` | infer-bim-1-sheets (1), sheets-svg (1), sheets-pdf (1) | shapely, lxml-shapely, pypdf | thin |
| Overlay, transient preview | `✏️editor/🧵️gestures/🫧️overlay`; `✏️editor/🫧️transient` | unit (overlay 1 dir; transient 1 dir); latency | none | indirect only |
| Structure gesture | `✏️editor/🧵️gestures/🦴️structure` | none | none | NONE |

## 2. Parsers, importers, exports, costs, snapshots, renderers

| Feature | Source | Tests | Third-party oracle | Status |
|---|---|---|---|---|
| IFC import | `🚪️io/📥️import/🏗️ifc` | unit 85; no feature | none (ifcopenshell only on export side) | partial |
| IFC2x3 export | `🚪️io/📤️export/🏗️ifc` | unit 223; export-bim-1-ifc (10 scen) | ifcopenshell + validate | covered |
| IFC4 export | `🚪️io/📤️export/🏗️ifc/export_ifc4` | export-bim-1-ifc4 (9 scen: 7 differential, 2 round-trip) | ifcopenshell + validate | covered |
| IFC energy export | `🚪️io/📤️export/🏗️ifc/🔥️energy` | export-bim-1-ifc-energy (2 scen) | ifcopenshell | thin |
| gbXML export | `🚪️io/📤️export/🌿️gbxml` | unit 41; export-bim-1-gbxml (4 scen) | lxml, XSD validation | covered |
| gbXML parser | none (export only) | none | none | NONE |
| SVG export | `🚪️io/📤️export/🎨️svg` | unit 51; export-bim-1-svg (3), sheets-svg (1) | lxml-shapely-svg | covered |
| glTF export | `🚪️io/📤️export/🧊️gltf` | unit 39; export-bim-1-gltf (2) | three 0.182 (gltf) | thin |
| BCF export | `🚪️io/💬️bcf` | unit 12; export-bim-1-bcf (1) | oracle id `bim-1-bcf-xml` is NOT in the registry | partial |
| Energy export | `🚪️io/📤️export/🔋️energy` | unit 24; export-bim-1-energy (3) | oracle id `bim-1-jsonschema-numpy-energy` is NOT in the registry | partial |
| PDF sheets export | `🚪️io/📤️export/📄️sheets` | unit 32; export-bim-1-sheets-pdf (1) | pypdf | thin |
| CSV, JSON export | `🚪️io/📤️export/📊️csv`, `🧾️json` | unit 8 and 6; no feature | none | NONE (differential) |
| Costs | `🧬️schema/💡️inferences/💰️costs` | unit 0; costs (4 scen) | sympy | partial (see gaps) |
| Quantities | `🧬️schema/💡️inferences/🧮️quantities` | infer-bim-1-quantities (2) | shapely | covered, thin |
| Psets, properties | `🧬️schema/💡️inferences/🏷️effective-properties` | infer-bim-1-psets (1) | jsonschema | thin |
| Phases | `🧬️schema/💡️inferences/🎭️phase-visibility` | infer-bim-1-phases (1) | ifcopenshell kernel | thin |
| Schedules | `🧬️schema/💡️inferences/📋️schedules` | infer-bim-1-schedules (2) | shapely | thin |
| Energy envelope | `🧬️schema/💡️inferences/🌡️energy-envelope` | unit 23; infer-bim-1-energy (3) | shapely | covered |
| Solids, bodies | `🧬️schema/💡️inferences/🧊️element-solids`, `📦️bodies` | unit 179; solids-rest (1); solids-three (1); wall-depth-three (1) | shapely, three-mesh; solids-rest imports `py_straight_skeleton`, which is not in the registry | covered, thin |
| Plan and diagnostics | `🧬️schema/💡️inferences/🗺️…`, `⚠️diagnostics` | infer-bim-1-plan-and-diagnostics (8) | shapely | covered |
| Model graph (incremental) | `🧬️schema/💡️inferences/🕸️model-graph` | unit 85; one `#[ignore]` benchmark; no feature | none | partial |
| Mutations | `🧬️schema/🧬️mutations` (240 mutation dirs under `🧫️fixtures/🧬️mutations`) | unit 84; mutate-model-1-any (3, exhaustive/long) | jsonpatch, deepdiff, jsonschema | covered (exhaustive level) |
| SQLite snapshot | `🚪️io/🪶️sqlite` | unit 7; TS test with fixtures (complete, corruptions, counts); no feature | `bun:sqlite` (same runtime engine, not independent) | partial |
| Text snapshot, grammar | `🚪️io/📝️text` | unit 0 in own tree; used indirectly by other suites | none | partial |
| Binary snapshot | `🚪️io/💾️binary` | unit 0; TS test only | none | NONE |
| Renderers (world, plan) | `🖌️render`, `👁️viewer` | unit 37 and 43; three.js in one TS unit test | none (no visual oracle) | partial |

Totals: 40 feature files carry an `@oracle-` tag. Of those, 38 reference a registered oracle, and 2 (BCF, energy) reference ids missing from `🔮️oracles/🔣️.json`. The registry has 16 oracle ids. 19 of the 40 suites have exactly one scenario.

## 3. Gap list

1. **Latency suite never runs by default.** `✏️editor/🧵️gestures/🧪️tests/⏱️latency/🦀️.rs` marks `every_tool_meets_the_interaction_latency_budget…` as `#[ignore]` (line 414). No `results.json` or `results.md` is committed; `🧬️schema/📊️results/🔣️.json` is only the schema.
2. **Two oracle ids are unregistered.** `bim-1-bcf-xml` (export-bim-1-bcf) and `bim-1-jsonschema-numpy-energy` (export-bim-1-energy) are referenced by features but absent from the registry. Their Python oracles run, but they are not registered third-party oracles.
3. **Untagged duplicate costs feature.** `🧪️tests/💰️costs/🧪️.feature` has the same four scenarios as `🥒️.feature` but no capability, oracle, or comparison tags.
4. **Roof has no differential test.** It appears only in the latency fixture and the schema.
5. **Column, beam, railing, grid, curtain wall have no differential test.** They appear only in the latency fixture and unit tests.
6. **Structure gesture has zero tests.** `✏️editor/🧵️gestures/🦴️structure` has no test directory.
7. **Costs has no unit tests.** `🧬️schema/💡️inferences/💰️costs` has 0 unit tests; only the sympy feature covers it.
8. **Snap, preview, transient and overlay have no timing or precision oracle.** Snap is tested only through the gesture unit suite's mirror module.
9. **IFC import has no oracle.** It has 85 unit tests and no feature file; the IfcOpenShell oracle covers only export.
10. **gbXML has no parser.** Only export is implemented and tested.
11. **Binary snapshot has no tests.** Text snapshot has no tests in its own directory.
12. **CSV and JSON export have no feature or third-party oracle.**
13. **SQLite oracle is not independent.** It uses `bun:sqlite`, the same runtime's engine.
14. **Renderers have no visual or pixel oracle.**
15. **Exhaustive and long levels gate many suites.** modify-bim-1, gestures-bim-1 and mutate-model-1-any run only at exhaustive or long level. Whether they run in default CI is not verified here.
16. **Thin single-scenario coverage.** 19 of 40 suites have one scenario each.

## 4. Performance and latency tests

- **Pointer, preview, snap latency suite.** `✏️editor/🧵️gestures/🧪️tests/⏱️latency/` replays 51 tool scenarios from `🧫️fixtures/🔣️.json` on a small model (9 walls, 2 beams, 1 curtain wall) and a tower model. It records per-move p50, p95 and max; first-move max; commit p95; and scaling of large over small.
- **Budgets.** Interactive profile: move p95 4 ms, move max 16 ms, first move 50 ms, commit p95 16 ms, scaling factor 2. Prototype profile (the default for debug builds): 40 / 160 / 2000 / 160 ms, scaling factor 4.
- **Python second implementation.** `⏱️latency/🐍️.py` validates the fixtures and re-judges results; it has no committed results to judge.
- **Other timing checks.** `🕸️model-graph/🧪️tests/📈️incremental/🦀️.rs` has an `#[ignore = "release benchmark"]` timing test. `🧊️element-solids/🧪️tests/🔬️unit/🦀️.rs` asserts under 20 seconds. Neither is an interactive-tool latency test.

## 5. Summary

1. The BIM plugin lives at `✏️s/🔌️plugins/🏙️bim` with the model artifact under `🗿️artifacts/🏢️model`, and the subset root is `S` (defined above).
2. There are about 40 Gherkin suites under `S/🧪️tests`, each with a `.feature`, a Rust adapter, and often a Python oracle.
3. Oracle comparison is registered for 38 suites via `S/🔮️oracles/🔣️.json` (16 registered ids; shapely, ifcopenshell, lxml, three, pypdf, sympy, jsonschema, jsonpatch, numpy).
4. Two suites (BCF, energy) reference unregistered oracle ids.
5. Rust unit tests total about 2259 across the subset, most in schema, io and editor.
6. Modeling tools are in `S/✏️editor/🧵️gestures`; roof, column, beam, curtain wall, railing and grid have no differential test.
7. Parsers: IFC import has unit tests only; gbXML is export-only; there is no binary snapshot test.
8. Latency suite covers all 51 tools with interactive and prototype budgets, but it is `#[ignore]`d and has no committed results.
9. Snap, preview and transient interactions have no dedicated timing or precision tests.
10. Priority fixes: un-ignore or schedule the latency suite, register the two missing oracle ids, add roof and curtain-wall scenarios, and delete the duplicate costs feature.
