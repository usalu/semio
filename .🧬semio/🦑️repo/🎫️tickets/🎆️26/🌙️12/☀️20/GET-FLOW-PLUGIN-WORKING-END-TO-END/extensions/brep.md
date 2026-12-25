# 📐️ Brep extension

Code: `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep`

## 🚦️ Status

**TypeScript run done; no Rust test has run.** On 24 December the Rust runs were paused on the coordinator's request, so that the Flow site build gets the memory. No brep run is queued.

- The dependencies compiled. The first target of `semio-s-plugin-flow-brep-tests` to fail was `original-brep-sections` with six errors in `🧪️tests/🔬️unit/✂️original-sections.rs`; they are fixed but not compiled.
- Other test targets may have errors too; the check that would list them all has not completed.
- Next: `cargo check --keep-going --all-targets` for the three crates, then `rust-local-test.sh ext-brep`.

## 🚧️ Errors outside this folder

Both fixed by the coordinator: `notices` missing in the plugin media declaration, and `IoFidelity`, `Notice`, `Noticed` not exported at the root of `semio_plugin`.

## 🔒️ Lock file

The first Rust run stopped on `--locked`: `Cargo.lock` of this extension lacked `semio-plugin-media-artifact`. `repo cargo … update --workspace --offline` added that one package.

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

## 🧮️ Operators (192)

Every operator has at least one case. "Refusals pinned" lists the operators with a case that expects a refusal. The results are pending the Rust run.

| Group (`brep.`) | Operators | Cases | Refusals pinned |
|---|---|---|---|
| `bool` | 5 | 7 | `bool.unionAll` |
| `brep` | 1 | 1 | – |
| `curve` | 18 | 59 | `curve.divide`, `curve.extend`, `curve.frames`, `curve.join`, `curve.offset`, `curve.project`, `curve.split`, `curve.trim` |
| `edge` | 1 | 1 | – |
| `eval` | 8 | 8 | – |
| `face` | 1 | 1 | – |
| `geometry` | 1 | 1 | – |
| `intersect` | 7 | 11 | `intersect.contours`, `intersect.sectionCurves` |
| `io` | 8 | 8 | – |
| `measure` | 10 | 10 | – |
| `mesh` | 60 | 60 | – |
| `plane` | 6 | 15 | `plane.construct`, `plane.fromFace`, `plane.fromPoints`, `plane.offset`, `plane.rotate` |
| `prim3d` | 11 | 18 | `prim3d.boxOnPlane`, `prim3d.coneOnPlane`, `prim3d.cylinderOnPlane`, `prim3d.sphereOnPlane`, `prim3d.torusOnPlane` |
| `select` | 2 | 6 | `select.facesByDirection`, `select.largestFace` |
| `shell` | 1 | 1 | – |
| `solid` | 14 | 15 | – |
| `surf` | 8 | 11 | `surf.grid` |
| `sweep` | 6 | 6 | – |
| `topology` | 7 | 10 | `topology.edges`, `topology.faces`, `topology.vertices` |
| `util` | 5 | 5 | – |
| `vertex` | 1 | 1 | – |
| `xform` | 11 | 16 | `xform.curveArray`, `xform.orient` |

## 🧪️ Tests

- `🧪️tests/🧫️fixtures/🧭️modelling/🔣️.json`: 271 cases.
- `🧪️tests/🔬️unit/🧭️modelling.rs`: runs the cases, checks translations, icons and short names, and the progress and cancel behaviour.
- TypeScript, 58 files: **225 pass, 2 fail**. Both failures read the packaged `🧩️component/🔣️.json` of 20 December, which is stale:
  - `🥽️mesh/🧪️tests/🔬️unit/🟦️.ts`: expects short name `DX`, the descriptor still says `DIRX`.
  - `🧪️tests/🔬️unit/🧺️whole-ports.test.ts`: the descriptor lacks seven list ports of newer operators.

## 🔌️ Registry switch

- `extension_manifest_json` now calls `extension_manifest` with the translations file; the bundle contributes one `flow.extension` topic.
- `brep.text` removed with Brep's `text` schema, which clashed with Primitive's. Text comes from Primitive.
- `text_schema` in `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧰️operator-registration` has no caller left (not Brep-owned).
- The new modules import `authoring` through the `flow` dependency; Brep's `flow_extension_sdk` is the evaluation crate and has none.

## 🔍️ Review of 23 December

- Deleted nine stale copies of source files at the extension root (`🔪️booleans-and-transforms`, `🧲️features-intersect-evaluate-and-topology`, `📏️measure-utilities-and-io`, `🔶️primitives-curves-surfaces-and-sweeps`, `⏳️staged`, `🗺️planes`, `〽️paths`, `🧲️selection`, `🍰️slicing`). No manifest or `#[path]` referred to them; the live files are under `🛠️operators` and `🧭️modelling`.
- `Cargo.lock`: added `semio-plugin-media-artifact`.
- `🧪️tests/🔬️unit/✂️original-sections.rs`: normals are `Vec3`, one closure type annotated, one path qualified.
- `🧭️modelling/🍰️slicing`: `intersect.contours` refuses more than 4096 heights; `surf.grid` takes the normal just inside the grid at a singular point and refuses where there is none, instead of returning a zero vector.
- `🌐️translations/🔣️.json`: removed the entry of the unregistered `brep.text`.
- Fixture: new case "grid on a sphere reaches the poles".
- The DWG claim in the audit notes is wrong: export and import use the real AC1024 codec (see DWG decision).
- `holes` drilling runs its staged kernel operation with an unbounded step budget; the algorithm still advances one unit per step, but copying the input and publishing the result are one step each.
- `read_channel_number` (shared session crate, not Brep-owned) accepts NaN and infinity.

## 📌️ Open

- Compile and run the Rust tests; fix failures. The new `🍰️slicing` code and the sphere grid case are not compiled or run yet.
- Regenerate `🧩️component/🔣️.json` (needs a component build), then rerun the two TypeScript files.
