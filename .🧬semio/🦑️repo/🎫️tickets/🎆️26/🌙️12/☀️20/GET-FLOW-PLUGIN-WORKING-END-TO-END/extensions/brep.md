# 📐️ Brep extension

Code: `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep`

## 🚦️ Status

**Written, not yet verified.** My own Rust and TypeScript runs were stopped under `build-queue-rule.md`; the main session runs the combined builds and sends errors and results back.

## 🧭️ Design

- `⏳️staged`: one operator and job shape for heavy work. A computation is a list of small steps with progress; cancelling disposes every handle it created, one per step.
- `🗺️planes`, `〽️paths`, `🧲️selection`, `🍰️slicing`: the new operators, registered in `🧾️register-operators/🧭️modelling-operators`.
- Names, summaries and channel names (en, de) come from `🌐️translations/🔣️.json`; icons and short names from `🏷️catalogue/🔣️.json`; `describe` applies both. Generator: `brep/generate-metadata.py`.
- Quality is declared in `NODE_KERNEL_METHOD` and `COMPOSED_OPERATOR_QUALITY`, no longer in summaries.
- A plane is `{"$schema":"plane", origin, xAxis, yAxis, normal}`.

## 🆕️ New operators

| Group | Ids (`brep.` prefix) |
|---|---|
| Planes | `plane.` `construct`, `fromPoints`, `offset`, `rotate`, `deconstruct`, `fromFace` |
| Primitives on planes | `prim3d.` `boxOnPlane`, `cylinderOnPlane`, `sphereOnPlane`, `coneOnPlane`, `torusOnPlane` |
| Placement | `xform.orient`, `xform.curveArray` |
| Curves | `curve.` `divide`, `frames`, `offset`, `trim`, `join`, `project` |
| Slicing | `intersect.sectionCurves`, `intersect.contours`, `surf.grid`, `bool.unionAll` |
| Topology | `topology.` `faces`, `edges`, `vertices`; `select.facesByDirection`, `select.largestFace` |

Component names are `<kind>.<direction>.<rank>`, for example `face.+z.0`.

## 🖊️ DWG decision

`brep.io.exportDwg` and `brep.io.importDwg` **stay**: they do write and read DWG. `export_mesh` and `import_mesh` in `NODE_KERNEL_METHOD` name the kernel method they wrap (tessellated, polygon-mesh quality), not the file format.

- Export: the shape is tessellated, `mesh_to_dwg_drawing` builds polyface mesh entities, and the stdio `dwg` codec writes AC1024 (AutoCAD 2010) binary, returned as Base64.
- Import: the same codec reads Base64 DWG and turns its mesh entities into geometry.
- Independent check of the codec: the `acadrust` oracle tests of the stdio `dwg` artifact. Brep case `io.exportDwg` pins the `AC1024` header, `io.importDwg` reads the export back.
- Their summaries now say that the file holds a triangle mesh, not exact solids.

## 📤️ STEP delivery

Flow's `brep.io.exportStep` uses Brep's own retained `StepWrite` stage (`〰️analytic-curves`). `StepSessionDelivery` lives in the stdio `step` plugin (`…/📐️geometry/📤️session-delivery`), not under the framework flow geometry module, and serves the ISO 16757 export command. Flow does not need it; the core session has nothing to change.

## 🧪️ Tests (not yet run)

- `🧪️tests/🧫️fixtures/🧭️modelling/🔣️.json`: 239 cases, every registered operator has one.
- `🧪️tests/🔬️unit/🧭️modelling.rs`: runs the cases, checks translations, icons and short names, and the progress and cancel behaviour.
- `🧪️tests/🔬️unit/🧭️modelling-measures.test.ts`: volumes, areas and centroids recomputed with three.js.

## 🔌️ Registry switch

- `extension_manifest_json` now calls `extension_manifest` with the translations file; the bundle contributes one `flow.extension` topic.
- `brep.text` removed with Brep's `text` schema, which clashed with Primitive's. Text comes from Primitive.
- `text_schema` in `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧰️operator-registration` has no caller left (not Brep-owned).
- The new modules import `authoring` through the `flow` dependency; Brep's `flow_extension_sdk` is the evaluation crate and has none.

## 🧪️ TypeScript run (fast path)

- `🧭️modelling-measures.test.ts`: 3 pass, 0 fail.
- `🥽️mesh/🧪️tests/🔬️unit/🟦️.ts`: 22 pass, 1 fail ("packaged BRep channels satisfy typed schema and portable identities"). The packaged `🧩️component/🔣️.json` (20 December) is stale; the channel fixture matches the catalogue (16 values checked). It passes only once the build regenerates the descriptor.

## 📌️ Open

- Compile and run all tests; fix failures.
- Regenerate `🧩️component/🔣️.json` after the metadata changes.
- Operator status table and the list of operators that refuse, from the test run.
