# BIM oracle run (dec5)

Scope: every standalone oracle entry point under `✏️s/.../🪆️subsets/✳️any/🧪️tests/*` (40 entries: 37 Python `🐍️.py`, 3 TypeScript `🟦️.ts`). Python runs use the locked workspace interpreter `.cache/b/d/m/python/environments/workspace-3b97251b6599d245/bin/python` (3.14.4, sympy, ifcopenshell, shapely, lxml, numpy, jsonschema present). TypeScript runs use `repo tools exec --light bun -- <file>`. Only `check` mode (read-only) and the bare TS run were used; no `write`, no cargo, no builds. Concurrency 4. Check-mode file snapshot before and after the run: 0 files changed.

Routing note: `repo tools exec --light python -- <file>` runs a Python without the oracle dependencies (ModuleNotFoundError for numpy, jsonschema, ifcopenshell, sympy on all 37 entries). The locked workspace interpreter is required. `repo test-file` has no Python route.

| Suite | Entry point invoked | Exit | Status | First relevant output line |
|---|---|---|---|---|
| `🌡️infer-bim-1-energy` | `python 🐍️.py check <🧫️fixtures/💡️inferences/🌡️energy-envelope>` | 0 | PASS | check: oracle agrees |
| `🌿️export-bim-1-gbxml` | `python 🐍️.py check <🧫️fixtures/🌿️gbxml>` | 0 | PASS | check: oracle agrees (lxml (6, 1, 3, 0), shapely 2.1.2, numpy 2.5.0, gbXML 7.03 XSD) |
| `🎨️export-bim-1-svg` | `python 🐍️.py check <🧫️fixtures/🚪️svg>` | 0 | PASS | check: oracle agrees (lxml (6, 1, 3, 0), shapely 2.1.2) |
| `🎭️infer-bim-1-phases` | `python 🐍️.py check <🧫️fixtures/🏗️ifc>` | 0 | PASS | (silent exit 0) |
| `🎲️infer-bim-1-solids-three` | `bun 🟦️.ts (no args)` | 0 | PASS | (silent exit 0) |
| `🏔️solids-bim-1-wall-depth-three` | `bun 🟦️.ts (no args)` | 0 | PASS | (silent exit 0) |
| `🏗️export-bim-1-ifc` | `python 🐍️.py check <🧫️fixtures/🏗️ifc>` | 0 | PASS | check: oracle agrees (ifcopenshell 0.8.4.post1) |
| `🏘️infer-bim-1-zones` | `python 🐍️.py check <🧫️fixtures/💡️inferences/🏘️zones>` | 0 | PASS | check: oracle agrees |
| `🏙️mutate-model-1-any` | `python 🐍️.py check <🧫️fixtures/🧬️mutations>` | 0 | PASS | jsonpatch 1.33, deepdiff 9.1.0, jsonschema: 1576 quintet(s), oracle agrees |
| `🏠️infer-bim-1-spaces` | `python 🐍️.py check <🧫️fixtures/💡️inferences/🛋️spaces>` | 0 | PASS | check: oracle agrees |
| `🏢️export-bim-1-ifc4` | `python 🐍️.py check <🧫️fixtures>` | 0 | PASS | check: oracle agrees (ifcopenshell 0.8.4.post1) |
| `🏷️infer-bim-1-psets` | `python 🐍️.py check <🧫️fixtures/💡️inferences/🏷️effective-properties>` | 0 | PASS | check: oracle agrees |
| `💬️export-bim-1-bcf` | `python 🐍️.py check <🧫️fixtures/🚪️bcf/🏢️frame/issues.bcf>` | 0 | PASS | check: oracle agrees (lxml (6, 1, 3, 0), numpy 2.5.0, 3 topics) |
| `💰️costs` | `python 🐍️.py check <🧫️fixtures/💡️inferences/💰️costs/🔣️.json>` | 0 | PASS | sympy 1.14.0: oracle agrees |
| `📄️infer-bim-1-sheets` | `python 🐍️.py check <🧫️fixtures/💡️inferences/📄️sheet-layout>` | 0 | PASS | check: oracle agrees |
| `📋️infer-bim-1-schedules` | `python 🐍️.py check <🧫️fixtures/💡️inferences/📋️schedules>` | 0 | PASS | check: oracle agrees |
| `📏️infer-bim-1-annotations` | `python 🐍️.py check <🧫️fixtures/💡️inferences/🪧️annotation-layout>` | 0 | PASS | check: oracle agrees |
| `📖️export-bim-1-sheets-pdf` | `python 🐍️.py check <🧫️fixtures/🚪️sheets>` | 0 | PASS | check: oracle agrees |
| `📦️infer-bim-1-solids-rest` | `python 🐍️.py check <🧫️fixtures/💡️inferences/🧊️element-solids>` | 0 | PASS |   return lib.oriented_envelope(geometry, **kwargs) |
| `🔋️export-bim-1-energy` | `python 🐍️.py check <🧫️fixtures/🚪️energy>` | 0 | PASS | check: oracle agrees (jsonschema 4.26.0, numpy 2.5.0) |
| `🔥️export-bim-1-ifc-energy` | `python 🐍️.py check <🧫️fixtures/🏗️ifc/🔥️energy>` | 1 | FAIL | [FAIL] energy-2x3: the committed table differs from the measurement of the committed file |
| `🔲️infer-bim-1-ceilings` | `python 🐍️.py check <🧫️fixtures/💡️inferences/🔲️ceilings>` | 0 | PASS | check: oracle agrees |
| `🔳️infer-bim-1-wall-solids` | `python 🐍️.py check <🧫️fixtures/💡️inferences>` | 0 | PASS | check: oracle agrees |
| `🖨️export-bim-1-sheets-svg` | `python 🐍️.py check <🧫️fixtures/🚪️sheets>` | 0 | PASS | check: oracle agrees (lxml (6, 1, 3, 0), shapely 2.1.2) |
| `🖼️infer-bim-1-views` | `python 🐍️.py check <🧫️fixtures/💡️inferences/🖼️view-linework>` | 0 | PASS | check: oracle agrees (shapely 2.1.2) |
| `🗺️infer-bim-1-plan-and-diagnostics` | `python 🐍️.py check <🧫️fixtures/💡️inferences>` | 0 | PASS | check: oracle agrees |
| `🛝️infer-bim-1-ramps` | `python 🐍️.py check <🧫️fixtures/💡️inferences/🛝️ramp-runs>` | 0 | PASS | check: oracle agrees |
| `🛠️gestures-bim-1` | `python 🐍️.py check <🧫️fixtures/🛠️gestures/🔣️.json>` | 0 | PASS | ok: 60 cases agree with numpy 2.5.0 and shapely |
| `🛤️infer-bim-1-stair-runs` | `python 🐍️.py check <🧫️fixtures/💡️inferences/🪜️stair-runs>` | 0 | PASS | check: oracle agrees |
| `🧊️export-bim-1-gltf` | `🧫️fixtures/🧊️gltf` | 0 | PASS | check: oracle agrees on 🪑️components (three 0.182.0) |
| `🧗️infer-bim-1-wall-depth` | `python 🐍️.py check <🧫️fixtures/💡️inferences/🧗️wall-depth>` | 0 | PASS | check: oracle agrees |
| `🧙️modify-bim-1` | `python 🐍️.py check <🧫️fixtures/🧙️modify/🔣️.json>` | 0 | PASS | ok: 36 cases agree with numpy 2.5.0 and shapely |
| `🧬️infer-bim-1-families` | `python 🐍️.py check <🧫️fixtures/💡️inferences/🧬️families>` | 0 | PASS | check: oracle agrees |
| `🧮️infer-bim-1-quantities` | `python 🐍️.py check <🧫️fixtures/💡️inferences/🧮️quantities>` | 0 | PASS | check: oracle agrees |
| `🧱️infer-bim-1-wall-joins` | `python 🐍️.py check <🧫️fixtures/💡️inferences>` | 0 | PASS | check: oracle agrees |
| `🪑️infer-bim-1-components` | `python 🐍️.py check <🧫️fixtures/💡️inferences/🪑️components>` | 0 | PASS | check: oracle agrees |
| `🪜️infer-bim-1-levels-and-wall-heights` | `python 🐍️.py check <🧫️fixtures/💡️inferences>` | 0 | PASS | check: oracle agrees |
| `🪟️infer-bim-1-opening-frames` | `python 🐍️.py check <🧫️fixtures/💡️inferences/🪟️opening-frames>` | 0 | PASS | check: oracle agrees |
| `🪣️infer-bim-1-finishes` | `python 🐍️.py check <🧫️fixtures/💡️inferences/🎨️finishes>` | 0 | PASS | check: oracle agrees |
| `🪪️export-bim-1-zoning` | `python 🐍️.py check <🧫️fixtures/🏗️ifc>` | 0 | PASS | check: oracle agrees (ifcopenshell 0.8.4.post1) |

Totals: 40 entries, 39 PASS, 1 FAIL.

Vacuous passes (exit 0 but nothing checked standalone): `🎲️infer-bim-1-solids-three/🟦️.ts` and `🏔️solids-bim-1-wall-depth-three/🟦️.ts` export `defineTestAdapter` objects with no `main`; they only run inside the conformance host against the Rust subject, which is not built. `🎭️infer-bim-1-phases` check is silent on success (no problems found).

Not run: `🏗️export-bim-1-ifc` sub-oracles (`classification-psets`, `kernel-helpers`, `template-library`, `ramps`, `wall-depth`, `element-checks`, `components`) are modules imported by the parent script and have no own entry point; they were covered by the parent run.

Commands are relative to the tests folder; full invocation pattern: `<python> 🐍️.py check <fixture>` with `cwd` = tests folder, `bun 🟦️.ts check <fixture>` for the gltf oracle. Runner: `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/bim-oracles-run-dec5.py`.
