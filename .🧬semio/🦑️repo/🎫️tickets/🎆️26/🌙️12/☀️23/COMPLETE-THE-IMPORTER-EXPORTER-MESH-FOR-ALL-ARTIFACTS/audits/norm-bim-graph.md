# Read-only audit: norm, bim, energy, flow, dag, wires, jack, rewriting

Scope: `✏️s/🔌️plugins/` artifacts 📕️norm (15 norms plus `🖐️handcrafted-rows`), 🏙️bim (model), 🔋️energy (model), 🌊️flow, 🕸️dag, 💡️reasoning (wires), 🔱️trinity (jack, rewriting). Target matrix and cell definition from `../plan.md`.

Method: static reading only. Nothing was built, run or edited in the source tree. Declared kinds were read from the `import_stdio_kinds` / `export_stdio_kinds` functions and from `IoDeclaration.entries` (`io()`), and cross-checked against the file tree. "Reachable" means a user-facing `RequestFileOpen`, format choice (`FORMATS`), or export toggle is present in the editor source. "Tests" means test functions in the leaf crate or a test-path reference to the leaf's type, found by a whole-tree search of the seven plugin roots.

Snapshot caveat: the energy export tree changed while this audit ran (`io/📤️export/🦀️.rs` and the `⚡️idf` export leaf were modified at 21:42 and the leaf moved under `🧵️serializers/🗿️artifacts/⚡️idf`). The jack `📤️export`/`📥️import` Rust leaves were also absent at the second check. Re-verify those cells before acting on them.

Not checked: every leaf body (only the leaves named below were opened), any build or test run, third-party oracles beyond the EnergyPlus test name, the generic shell file-open and save path (accept lists and extension mapping in the framework), TypeScript mirrors (`🟦️.ts`), and fidelity diagnostics at runtime.

Helper scripts: `packages/norm-bim-graph/crate-stats.sh` (crate name → source folder, rust file count, test count, stub markers).

---

## 1. Structural findings (apply to every cell below)

1. **Leaf folders are reached through other crates, not through in-tree `#[path]` mounts.** Most bim export leaves are separate `📦️packages/🦀️rust` crates (`semio-s-artifact-bim-model-ifc`, `-svg`, `-sheets`, `-gbxml`). The graph artifacts (dag, wires, flow, rewriting) re-export their json/txt serializers and deserializers with `pub use` from another crate, not from the in-tree `🧵️serializers` / `🧩️deserializers` folder. The in-tree folder is therefore not mounted by its own artifact.
2. **Some production leaves live inside test trees.** The following crates have their source under `…/🧪️tests/🔬️unit/📦️packages` or `…/🧬️schema/…/🧪️tests`:
   - bim glTF export (`semio-s-artifact-bim-model-mut-any-190`, folder `schema/🧪️tests/🔬️unit`, 3 rs files, 0 test functions)
   - bim energy export (`semio-s-artifact-bim-model-tests-5`, folder `schema/💡️inferences/🧪️tests/🔬️unit`, 3 rs files, 0 test functions)
   - bim JSON export (`semio-s-artifact-bim-model-wall-geometry`, folder `schema/🧬️mutations/🦉️wall-geometry`, 4 rs files, 0 test functions)
   - flow json/txt serializers (re-exported from `semio_s_artifact_flow_flow_tests`, package under `schema/💡️inferences/🧪️tests/🔬️unit`)
3. **Suspected unresolved path (static, not compiled): dag.** The dag artifact root re-exports `semio_s_artifact_dag_dag_inferences::standards::v1::subsets::any::io::{import,export}::…::{json,txt}`. The package root of that crate (`🧬️schema/💡️inferences/📦️packages/🦀️rust/🦀️.rs`, 21 lines) declares only `mod mirror` and uses `crate::standards::…` without declaring `standards`. Either the dag io leaves do not compile, or the mount is elsewhere. Verify with a build before relying on dag json/txt.
4. **No norm artifact has an io leaf folder.** Norm io is `binary`, `text`, `sqlite`, `records` only. Foreign formats are absent from the norm tree.
5. **Editor reachability is mostly absent for the graph and energy artifacts.** No `RequestFileOpen` and no format list was found in the flow, dag, energy, jack or rewriting editors. Wires declares `export_stdio_kinds: ["stdio.json"]` and `import_stdio_kinds: ["stdio.json"]` at `💡️reasoning/…/✏️editor/🦀️.rs:851-852`; txt is not declared there.
6. **Silent data loss is declared in docs but not surfaced.** Bim leaves declare `IoFidelity::Lossy` (ifc, gbxml, bcf). A grep for `fidelity` in the bim editor returns no match, so the lossy warning never reaches the user.

---

## 2. Norm (📕️norm)

### 2.1 Shared contract: `📇️registry/🧬️contract/🖥️app-surface/🪟️manifest-and-media/🦀️.rs`

| Function (line) | What it does | Format capability |
|---|---|---|
| `artifact_kind_spec(variant, label, schema)` (~218-234) | Builds `ArtifactKindSpec` | `export_formats: []`, `import_formats: []`, `export_stdio_kinds: []`, `import_stdio_kinds: []` |
| `norm_io(variant, schema)` (~236-275) | Builds `AppIo` ports: `model:in`, `report:out` | `export_formats: Vec::new()`, `import_formats: Vec::new()` |
| `export_media(port, variant, schema, document)` (~283-296) | `report:out` → JSON string of `CheckReport` (structured, schema `computation.norm.<variant>`); `artifact:out` → base64 of the native pack; any other port → `NotImplemented` | No format parameter. Only two port-based payloads. |
| `import_media(port, media)` (~302-307) | `model:in` → `Ok(Emit::default())`, the payload is accepted and discarded; `artifact:in` → refused; other → `NotImplemented` | **Silent drop** of any `model:in` payload (line 303). |

Answer to "is there one contract that serves all norms": partially. The contract is generic over `variant` and `schema`, so it can serve all 15 norms at once as a media-port layer. It cannot express foreign formats today: the format lists are empty, and `export_media` / `import_media` take no format. A shared norm IO contract would need format lists populated and a format argument on both functions.

The only payloads the shared contract produces are the `report:out` JSON and the `artifact:out` native pack. Neither is a foreign file format.

### 2.2 Per-artifact io (all 15 norms)

| Artifact | io/🦀️.rs | Kinds declared (import/export) | Foreign leaves | Editor file open | Notes |
|---|---|---|---|---|---|
| ⚖️en1990 | yes | `s.norm-eurocode.en1990` (native dialect, not a foreign format) | none | none | DSL and pack only |
| ⚡️din18599 | yes | none | none | none | native only |
| 🌍️en1997 | yes | none | none | none | native only |
| 🌬️din16798 | yes | none | none | `hourly-source-issuer.rs:74-75` `RequestFileOpen`, `accept = "application/json,.json"` | JSON hourly weather, the only norm file open found |
| 🏋️en1991 | yes | none | none | none | native only |
| 🏛️en1992 | yes | none | none | none | native only |
| 🏭️vdi3805 | yes | none | JSON functions only (see 2.3) | none | no IFC or STEP output |
| 📇️iso16757 | yes | none | IFC4 and JSON functions (see 2.3) | none | IFC not reachable |
| 🔩️en1993 | yes | none | none | none | native only |
| 🧩️en1994 | yes | none | none | none | native only |
| 🧱️din4108 | yes | none | none | none | native only |
| 🪨️en1996 | yes | none | none | none | native only |
| 🪵️en1995 | yes | none | none | none | native only |
| 🪶️en1999 | yes | none | none | none | native only |
| 🫨️en1998 | yes | none | none | none | native only |
| 🖐️handcrafted-rows | **no io/🦀️.rs** | not checked | not checked | not checked | root `🦀️.rs` (5400 bytes) only, not opened |

Norm-wide: no `📥️import` or `📤️export` leaf exists in any norm artifact. Declared import/export kinds for the 14 non-en1990 norms are empty.

### 2.3 iso16757 and vdi3805 cells

| Cell | Implementation | Declared | Reachable | Tests | Dropped |
|---|---|---|---|---|---|
| iso16757 IFC4 export (STEP, IFC4 type library) | Real: `catalogue_to_ifc4` (`📇️iso16757/…/🚪️io/🦀️.rs:73`) calls `export_ifc_step` (`…/🧬️schema/💡️inferences/⚖️checks/🧰️check-builders/🧩️parts/🏛️ifc/🦀️.rs:244`, file 746 lines). No stub markers found in that file. | no (not in kinds) | no. The only caller is the definition itself; no editor reference. | unit: `…/🧬️schema/🧪️tests/⚖️compliance/🦀️.rs:61` calls `export_ifc_step` (not read in full). No third-party IFC oracle found. | Text fields are refused above `IFC_IDENTIFIER_BYTES` (1020) and `IFC_TEXT_BYTES` (4096), which is an error, not a silent drop. Remainder not checked. |
| iso16757 IFC import | missing | no | no | no | n/a |
| iso16757 JSON export | Real: `catalogue_to_json` (`io/🦀️.rs:68`), `dictionary_to_json` (`:82`) | no | no | `io/🧪️tests/🔬️json-serializers/🦀️.rs:7` (not read in full) | not checked |
| iso16757 JSON import | Real: `catalogue_from_json` (`:78`) | no | no | same test folder | not checked |
| iso16757 csv/tsv/xlsx/docx/pdf | missing | no | no | no | n/a |
| vdi3805 JSON export | Real: `catalog_to_json` (`io/🦀️.rs:67`), `document_to_json` (`:75`) | no | no | `io/🧪️tests/🔬️json-serializers/🦀️.rs:6,11` (not read in full), `🔬️diff-codecs` (not checked) | not checked |
| vdi3805 JSON import | Real: `catalog_from_json` (`:71`), `document_from_json` (`:79`) | no | no | same | not checked |
| vdi3805 IFC / STEP | **missing**: no IFC or STEP symbol found in vdi3805 | n/a | n/a | n/a | n/a |

Note: the brief's expectation of "their own IFC/STEP outputs" holds only for iso16757, and only as an unreachable function.

### 2.4 Norm rows of the target matrix (csv, tsv, xlsx, json, docx/pdf report)

| Format | Status for all 15 norms |
|---|---|
| json (import and export) | missing for 13 norms; `report:out` (CheckReport JSON) and `artifact:out` (native pack) exist in the shared contract, but only as shell media ports. Shell reachability not checked. |
| csv, tsv, xlsx | missing everywhere (no leaf, no kind, no editor choice) |
| docx, pdf report export | missing everywhere |

---

## 3. Bim (🏙️bim, model)

Declared entries in `🗿️artifacts/🏢️model/…/🚪️io/🦀️.rs` `io()` (lines 27-72). Editor source: `✏️editor/🎮️commands/📤️export-model/🦀️.rs` and `✏️editor/🎛️chrome/🦀️.rs`.

Editor export toggles (chrome `🦀️.rs:224`): ifc2x3, ifc4, gbxml, glb, svg, csv. Export command `FORMATS` (`export-model/🦀️.rs:32`): ifc2x3, ifc4, gbxml, glb, svg, csv, bcf. Sheets `FORMATS` (`export-sheets/🦀️.rs:30`): svg, pdf. Import: `import-issues/🦀️.rs:37` `RequestFileOpen` for BCF (accept constant not read).

### 3.1 Export

| Format | Implementation (path) | Declared (io()) | Editor (file:line) | Tests | Dropped / notes |
|---|---|---|---|---|---|
| IFC2x3 | Real. Crate `semio-s-artifact-bim-model-ifc`, folder `io/📤️export/🏗️ifc` (57 rs) | yes, `ModelIntoIfc2x3` | yes: `export-model:32,105-106`, chrome `:224` | unit: 225 test fns in crate; `🧪️tests/🔬️unit`; `🔭️schema4` | Lossy (per `IoFidelity`): parametric constraints, derived inferences, pset templates. Not surfaced by editor. |
| IFC4 | Real, same crate, module `📚️ifc4` | yes, `ModelIntoIfc4` | yes: `export-model:32,105-106,125-126` | same crate | Lossy, same as IFC2x3 |
| glb (glTF binary) | Real code, located in a test tree: crate `semio-s-artifact-bim-model-mut-any-190`, folder `schema/🧪️tests/🔬️unit` (3 rs, 0 test fns) | yes, `ModelIntoGlb` | yes: `export-model:110-113`, chrome `:224` | 1 file referencing the type under `io/🧪️tests/🔬️unit` (not read); no oracle checked | not checked |
| gltf (`.gltf`, non-binary) | not found as a separate format; `io/📤️export/🧊️gltf` folder exists (9 subfolders), not checked | no | no | not checked | not checked |
| SVG (sheet and model views) | Real. Crate `…-svg`, folder `io/📤️export/🎨️svg` (16 rs, 51 test fns) | yes, `ModelIntoSvg` | yes: `export-model:115`, chrome `:224`; sheets `export-sheets:169-172` | 51 test fns; `io/🧪️tests/🔬️unit` | not checked |
| CSV (schedules, report) | Real. In-tree mount `io/📤️export/🦀️.rs:7` `#[path] csv`, plus `📊️csv/🧪️tests/🔬️unit` | yes, `export::csv::ModelIntoCsv` | yes: `export-model:116`, chrome `:224`, schedule `export-schedule-csv` | unit folder present (not read) | not checked |
| JSON | Real-looking, but source in `schema/🧬️mutations/🦉️wall-geometry` (4 rs, 0 test fns) | yes, `ModelIntoJson` | **no**: not in `FORMATS`, no chrome toggle | none found | not checked |
| Sheets PDF | Real. Crate `…-sheets` (14 rs, 32 test fns), PDF writer in `export-sheets:178-191` | yes, `ModelIntoSheetsPdf` | yes: `export-sheets:30` (pdf) | 32 test fns | not checked |
| gbXML | Real. Crate `…-gbxml` (23 rs, 42 test fns) | yes, `ModelIntoGbxml` | yes: `export-model:32,109`; gbxml-specific handling `play-app:369`, `export-model/🌿️gbxml` | 42 test fns | Lossy: envelope only, no structure, profiles or annotations. Not surfaced. |
| energy (model export for simulation) | Unknown. Crate `semio-s-artifact-bim-model-tests-5` in `schema/💡️inferences/🧪️tests/🔬️unit` (3 rs, 0 test fns); in-tree `io/📤️export/🔋️energy` also exists | yes, `ModelIntoEnergy` | **no** energy format in `FORMATS` | `🧪️tests/🔬️unit` folder present | not checked |
| BCF (`.bcfzip`) | Real. Folder `io/💬️bcf` (lib in io), `export_bcf` at `export-model:91` | yes, `ModelIntoBcf` | yes: `export-model:32,104,371,446` | `💬️bcf/🧪️tests/🔬️unit` | Lossy (per fidelity grep) |
| DXF / DWG | missing | no | no | no | n/a |
| XLSX | missing | no | no | no | n/a |
| IDF / EPJSON / EPW (energy formats of bim) | missing in bim; energy artifact has them (see section 4) | no | no | no | n/a |

### 3.2 Import

| Format | Implementation | Declared | Editor (file:line) | Tests | Dropped / notes |
|---|---|---|---|---|---|
| IFC2x3 | Real. Crate `semio-s-artifact-bim-model-ifc-2` at `io/📥️import/🏗️ifc` (41 rs, 91 test fns) | yes, `Ifc2x3IntoModel` | **no** file-open for .ifc found in bim editor | 91 test fns; `io/🧪️tests/🔬️unit` | not checked |
| IFC4 | Real, same crate | yes, `Ifc4IntoModel` | no | same | not checked |
| BCF | Real. `io/💬️bcf` | yes, `BcfIntoModel` | yes: `import-issues:37` `RequestFileOpen` (accept constant not read) | bcf unit folder | not checked |
| glb, json, csv, svg, gbxml, dxf, dwg, xlsx | missing (not declared) | no | no | no | n/a |

Bim target coverage vs plan: missing dxf, dwg, xlsx, and any glTF/JSON import. Export coverage is wide, but JSON export has no editor entry point.

---

## 4. Energy (🔋️energy, model)

Declared kinds (`🚪️io/🦀️.rs:15-20`): import and export `stdio.json`, `stdio.txt`, `stdio.zip`, `stdio.idf`.

| Format | Implementation | Declared | Editor | Tests | Dropped / notes |
|---|---|---|---|---|---|
| epJSON export | Real. `io/📤️export/🦀️.rs:14` mounts `🧵️serializers/🗿️artifacts/⚡️epjson/🔖️25.2` | yes (`DEP_*` dialects in io) | not found (no `FORMATS` or `RequestFileOpen` in energy editor) | `🧪️tests/🏛️export-epjson-runs-in-energyplus/🦀️.rs`: **third-party oracle** (runs EnergyPlus 25.2 on exported model, JSON Schema validation, ~25 s per case) | not checked |
| epJSON import | Real. `io/📥️import/🦀️.rs` mounts `🧩️deserializers/…/⚡️epjson` | yes | no | oracle above covers export direction only | not checked |
| JSON export/import | Real, mounted at `export/🦀️.rs:16` and `import` | yes | no | not checked | not checked |
| TXT export/import | Real, mounted at `export/🦀️.rs:18` | yes | no | not checked | not checked |
| ZIP export/import | Real folder `🎒️zip`, mounted at `export/🦀️.rs:20` | yes | no | not checked | not checked |
| IDF export | Real, mount at `export/🦀️.rs:23` now points to `🧵️serializers/🗿️artifacts/⚡️idf/🔖️25.2` (**moved during audit**, earlier was `export/⚡️idf`). Composer entry `compose_export_idf` at `🦀️.rs:134-139`. | yes | no | not checked | not checked |
| IDF import | Real, `io/📥️import/🧩️deserializers/🗿️artifacts/⚡️idf/🔖️25.2/✳️any/🦀️.rs` (99 lines), mounted `import/🦀️.rs:25-26` | yes | no | not checked | not checked |
| EPW (weather) | `🧩️extensions/🌦️epw` folder exists; io not checked | not checked | not checked | not checked | not checked |

Energy: the editor has no file-open or export choice for any format. Only the EnergyPlus oracle test is a third-party check, and it covers epJSON export only.

---

## 5. Flow (🌊️flow)

Declared kinds (`🚪️io/🦀️.rs:2-7`): import and export `stdio.json`, `stdio.txt`. Composer entries in `io_registry::entries()` (`🦀️.rs:75-135`): `ExportEntries` wrap `serialize_text`, so JSON export is declared through composer entries.

| Format | Implementation | Declared | Editor | Tests | Dropped / notes |
|---|---|---|---|---|---|
| JSON export | Real. `…/📤️export/🧵️serializers/🗿️artifacts/🔣️json/…/🦀️.rs` (`serialize`, `serialize_text`). `register()` is empty (`pub fn register() {}`). Re-exported from `semio_s_artifact_flow_flow_tests` (root `🦀️.rs:138-142`), whose package sits in a test tree. | yes (kinds and composer entry) | no `RequestFileOpen` or format choice found. Only a json text arg in `app-assembly:17` and `flow-play-app:353` (not a file). | 0 references to the leaf functions outside io | not checked |
| JSON import | Real. `📥️import/🧩️deserializers/…/🔣️json` (`deserialize`, `deserialize_text`); re-exported from `flow_tests` (`root 🦀️.rs:127-131`) | yes | no | 0 references | not checked |
| TXT export/import | Real folders `🔤️txt`, both `register()` empty | yes | no | 0 references | not checked |
| GraphML, csv edge list, svg/pdf/png | missing | no | no | no | n/a |

---

## 6. Dag (🕸️dag)

Declared entries (`io()` in `🚪️io/🦀️.rs`): json and txt, import and export.

| Format | Implementation | Declared | Editor | Tests | Dropped / notes |
|---|---|---|---|---|---|
| JSON export | Structure real: `DagIntoJson` (`…/🧵️serializers/🗿️artifacts/🔣️json/…/🦀️.rs`, 28 lines). Returns `IoPayload::Binary` of the `JsonSnapshot` **ArtifactPack** bytes, not plain RFC 8259 text (the leaf comment says "direct serde_json"; the implementation does not do that). The json import leaf contains `let _ = STDIO_JSON_DOCUMENT_SCHEMA;`, a no-op. | yes, `DagIntoJson` | no (dag editor has no format choice; `✏️editor/🎚️config/🚪️io/🦀️.rs` not read) | **0 references** to `DagIntoJson` or `JsonIntoDag` outside io and the leaf itself | Byte format vs RFC 8259 is not verified (no oracle). Round-trip claim ("Exact") not verified by tests. |
| JSON import | `JsonIntoDag` (37 lines) decodes `JsonSnapshot` pack bytes | yes | no | 0 | as above |
| TXT export/import | `DagIntoTxt` (17 lines), `TxtIntoDag` (17 lines), real-looking | yes | no; `✏️editor/📌️panels/🧪️tests` references `TxtIntoDag`/`DagIntoTxt` (a panel test, not round trip) | panel test only | not checked |
| Packaging | **suspected unresolved** (see 1.3): dag root re-exports from `semio_s_artifact_dag_dag_inferences::standards::…`, and that crate root does not declare `standards` | n/a | n/a | n/a | n/a |
| GraphML, csv, svg, pdf, png | missing | no | no | no | n/a |

---

## 7. Wires (💡️reasoning / 🔌️wires)

Declared entries (`io()` in `🚪️io/🦀️.rs:13-35`): `WiresIntoJson`, `JsonIntoWires`, `WiresIntoTxt`, `TxtIntoWires`. Editor declares `export_stdio_kinds: ["stdio.json"]` and `import_stdio_kinds: ["stdio.json"]` (`✏️editor/🦀️.rs:851-852`), so txt is not in the editor declaration.

| Format | Implementation | Declared | Editor | Tests | Dropped / notes |
|---|---|---|---|---|---|
| JSON export | Real: `WiresIntoJson` (22 lines) in `📤️export/🧵️serializers/🗿️artifacts/🔣️json/…/🦀️.rs`; re-exported from `semio_s_artifact_reasoning_wires_snapshot_2` (`root 🦀️.rs:89-90`) | yes | yes (editor kinds `stdio.json`, `🦀️.rs:851`) | 2 files reference the type (io and the json leaf) | not checked |
| JSON import | Real: `JsonIntoWires` (28 lines); import re-exported from `…_schema` (`root:79`) | yes | yes (`🦀️.rs:852`) | 2 files | not checked |
| TXT export/import | Real: `WiresIntoTxt` (17), `TxtIntoWires` (17) | yes | **no** (not in editor kinds) | `TxtIntoWires`: one panel test (`✏️editor/📌️panels/🧪️tests/🔬️unit`) | not checked |
| Packaging | import/export mount path not traced beyond the root re-exports | n/a | n/a | n/a | n/a |

---

## 8. Jack (🔱️trinity / 🔌️jack)

| Format | Implementation | Declared | Editor | Tests | Dropped / notes |
|---|---|---|---|---|---|
| JSON export/import | **TypeScript-only leaves**: `📤️export/🧵️serializers/🗿️artifacts/🔣️json/…/🟦️.ts` and `📥️import/🧩️deserializers/…/🟦️.ts`. **No Rust leaf** in `export` or `import` (verified: `find` returned only `.ts`) | no kinds fn, `io()` has only the native composer (`io/🦀️.rs:14`) | `args-bridge/🦀️.rs:64` `"loadDocumentJson"` (arg, not a file) | not checked | not checked |
| TXT export/import | TypeScript-only leaves (same) | no | no | not checked | not checked |

Jack has no Rust foreign format at all. The leaf folders exist only as TS, so the Rust mesh is absent (the TS mirror was not read).

---

## 9. Rewriting (🔱️trinity / ♻️rewriting)

Declared kinds (`io/🦀️.rs:3-8`): import and export `stdio.json`, `stdio.txt`. The `io_registry` composer entries (`io/🦀️.rs:69-127`) cover the native composer and export/import composition.

| Format | Implementation | Declared | Editor | Tests | Dropped / notes |
|---|---|---|---|---|---|
| JSON export | Leaf `📤️export/🧵️serializers/🗿️artifacts/🔣️json/…/🦀️.rs` exists (Rust and TS). Root `🦀️.rs:228-233` re-exports `txt` (and json) from `semio_s_artifact_trinity_rewriting_mut_any`. Mount not traced beyond that. | yes (kinds) | no. Editor args `setLhsJson`, `setRhsJson` (`args-bridge/🦀️.rs:57-58`) are text args. | 0 references to the leaf functions outside io | not checked |
| JSON import | Leaf exists; root re-export at `🦀️.rs:222-223` from `…_rewriting_schema` | yes | no | 0 | not checked |
| TXT export/import | Leaf exists; re-exported (`🦀️.rs:233`) | yes | no | 0 | not checked |

---

## 10. Ranked gaps

1. **Silent drop in norm `import_media("model:in")`**: payload is accepted and discarded (`📇️registry/🧬️contract/🖥️app-surface/🪟️manifest-and-media/🦀️.rs:302-304`). Violates the faithfulness rule.
2. **No norm has a file format leaf or format list.** Csv, tsv, xlsx, docx and pdf report are missing for all 15 norms. Json exists only as a shell media port (`report:out`, `artifact:out`), reachability not checked.
3. **Dag json/txt packaging may not compile**: root re-exports from `semio_s_artifact_dag_dag_inferences::standards::…`, and that crate root does not declare `standards`. Verify with a build.
4. **Bim JSON export has no editor entry point** (`ModelIntoJson`, declared, not in `FORMATS`, not in chrome toggles), and its source sits in a test tree (`schema/🧬️mutations/🦉️wall-geometry`).
5. **Bim glTF (glb) and energy exports are real code living in test trees** (`schema/🧪️tests/🔬️unit`, `schema/💡️inferences/🧪️tests/🔬️unit`) and have no test functions in those crates.
6. **Lossy fidelity is not surfaced** to the user for bim IFC, gbXML and BCF export (no `fidelity` reference in the bim editor).
7. **Graph artifacts have no file-open or export choice in the editors** (flow, dag, energy, jack, rewriting). Wires exposes only json (editor kinds at `✏️editor/🦀️.rs:851-852`).
8. **Jack has no Rust json/txt leaves** (TypeScript only), so the Rust mesh is missing.
9. **Flow `register()` is empty** on every serializer and deserializer leaf; the flow json/txt leaves are re-exported from a test-tree crate (`flow_tests`).
10. **No third-party oracle for graph json/txt, bim ifc/gltf/svg/csv, or iso16757 IFC**. Only energy epJSON has a third-party oracle (EnergyPlus). Test references to the io leaf types outside io are zero for dag, wires json, flow and rewriting.

Also: vdi3805 has no IFC or STEP output at all (the brief expected one; only iso16757 has IFC). Bim DXF, DWG and XLSX are missing for every bim format, and energy IDF/EPW reachability is not checked.
