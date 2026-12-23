# 🧱️ Solid and mesh 3D importer/exporter audit (read-only)

Scope: `cad`, `process3d`, `generation3d` (solid family), `lowpoly`, `remodeling`, `gisterrain` (mesh family), against the target matrix in `plan.md`. No source edited, nothing built or run. Survey script: `audits/leaves.sh`.

## Legend and base paths

Each cell: **Impl** (real / bridge / stub / missing, with file), **Decl** (declared: `S` = artifact schema `ArtifactKindSpec`, `IO` = io root `import_stdio_kinds()`/`export_stdio_kinds()`, `ED` = editor manifest), **Reach** (user can pick it in the editor, with file:line), **Tests**, **Drops** (data the path silently loses). "not checked" means I did not look.

"Leaf" means a file under `🚪️io/📥️import|📤️export/.../🗿️artifacts/<format>`. "Bridge" means format code in the io root or the editor, not in a leaf.

Base paths (all under `✏️s/🔌️plugins/`):

| Short | Path |
|---|---|
| CIO | `📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io` |
| CED | `📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor` |
| PIO | `🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io` |
| PED | `🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor` |
| GIO | `🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io` |
| GED | `🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor` |
| LIO | `💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io` |
| LED | `💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor` |
| RIO | `📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io` |
| RED | `📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor` |
| GZIO | `🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io` |
| GZED | `🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor` |

Leaf folders are named by the format folder, for example `CIO/📤️export/🧵️serializers/🗿️artifacts/🧊️gltf/🔖️2.0/✳️any/🦀️.rs`. Short form used below: `…/🧊️gltf/…`.

---

## 1. cad (solid family)

Key facts: the editor offers STEP, OBJ, STL, glTF, DWG export (`CED/🧰️kit/🦀️.rs:488`, format table `CIO/🦀️.rs:236-242`, choice at `CED/🧭️app-manifest/🦀️.rs:107`). Import picker accepts `.step .stp .obj .stl .glb .json .dwg` (`CIO/🛡️import-admission/🦀️.rs:79-86, 136-139`; picker `CED/🧵️retained-command-tools/📂️import-picker/🦀️.rs:53-58`). All solid codecs sit in the io root bridge (`CIO/🦀️.rs:315-420`), not in leaves. The only leaves are `…/🔣️json/…` import and export.

| Cell | Impl | Decl | Reach | Tests | Drops |
|---|---|---|---|---|---|
| STEP I | bridge, real: `CIO/🦀️.rs:391-395` (`import_step_object`, stdio `import_step_solid`); no leaf | S y (`CIO/…/🧬️schema/📸️snapshot/🦀️.rs:420`); IO n | y, `import-picker:53-58` | unit `CIO/🧪️tests/🔬️unit/🦀️.rs:106`; editor `CED/🧪️tests/📥️import-and-progress/🦀️.rs:595` | not checked |
| STEP E | bridge, real: `CIO/🦀️.rs:342-347` (kernel `export_step`, then semio/brep round trip); no leaf | S y (`:422`); IO n | y, `CED/🧭️app-manifest/🦀️.rs:107` (default), `CED/🎮️commands/📥️io/🦀️.rs:104-118` | unit `CIO/🧪️tests/🔬️unit/🦀️.rs:44` | not checked |
| glTF/glb I | bridge, real: `CIO/🦀️.rs:415-421` (`GlbImporter` → mesh → kernel); no leaf | S y ("glb", `:420`); IO n | y, accept `.glb` | none by name | B-rep replaced by tessellated mesh (by design, `:411-414`) |
| glTF E | bridge, real: `CIO/🦀️.rs:348-352` (`encode_mesh` Gltf); no leaf | S y ("gltf", `:422`); IO n | y, label "glTF" (`CIO/🦀️.rs:240`) | unit `CIO/🧪️tests/🔬️unit/🦀️.rs:224` (hand-decoded buffer, no third-party) | materials, colours, names: `materials: Vec::new()`, `uvs`/`colors` empty, `material_id: None` (`:270-276`) |
| OBJ I | bridge, real: `CIO/🦀️.rs:399-404` (`kernel.import_obj`); no leaf | S y; IO n | y, accept `.obj` | editor `:595`; unit `:284` (round trip of own export) | not checked |
| OBJ E | bridge, real: `CIO/🦀️.rs:329-333` (`SemioMeshToObj` + `encode_obj`); no leaf | S y; IO n | y, label "OBJ" | unit `:6`, `:34` (failing tessellation returns None), `:284` | materials, UVs, colours, names; tessellation failures skipped silently (`:265-268`); curve-only items dropped for non-STEP (`:315-327`) |
| STL I | bridge, real: `CIO/🦀️.rs:406-413` (`kernel.import_stl`); no leaf | S y; IO n | y, accept `.stl` | unit `:284` | not checked |
| STL E | bridge, real: `CIO/🦀️.rs:335-341` (binary, base64); no leaf | S y; IO n | y, label "STL" | unit `:20`, `:284` | as OBJ E |
| PLY I | **missing** | n | n | none | n/a |
| PLY E | **missing** | n | n | none | n/a |
| DWG I | bridge, real: `CIO/🦀️.rs:466-479` → `cad_document_from_dwg` (`:581`); no leaf | S y ("dwg", `:420`); IO n | y, accept `.dwg` | `CIO/🧪️tests/🔬️dwg-import/🦀️.rs:4,23`; unit `:275`; editor `CED/🧪️tests/📥️import-and-progress/🦀️.rs:431` | only non-empty layers become objects (`:557-580`); rest not checked |
| DWG E | bridge, real-ish: `CIO/🦀️.rs:353-358` writes a **triangle mesh** through `encode_mesh(Dwg)`, base64; no leaf | S y (`:422`); IO n | y, label "DWG" | unit `:260` (round trip through own DWG reader, no third-party) | names, materials (mesh path) |
| DXF I | **missing** | n | n | none | n/a |
| DXF E | **missing** | n | n | none | n/a |
| JSON I | leaf `CIO/📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs:12-14` **calls `ArtifactDsl::parse_dsl`, i.e. semio DSL text, not JSON** (defect); mounted `CIO/🦀️.rs:22` | S y (`:420`) | `.json` accepted; route to leaf not checked | none | n/a |
| JSON E | leaf `CIO/📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs:12-14` **calls `print_dsl`, DSL text labelled json** (defect); composed as `s.stdio.json` by `CIO/🦀️.rs:161-168`. The editor JSON download does **not** use the leaf: `CED/🎮️commands/📥️io/🦀️.rs:70-79` → `export_spatial_json` (`CED/🧰️kit/🦀️.rs:512`) → framework pack-json | S y (`:422`); IO export list n | JSON download reachable (`cad.selected.spatial.json`), leaf not | none | n/a |
| PNG E | **missing**; excluded on purpose: `CIO/🧪️tests/🔬️formats/🟦️.ts:14-18` ("png has no CAD route") | n | n | that test asserts absence | conflicts with plan (png E target) |

Decl note: `CIO/🦀️.rs:54-58` `import_stdio_kinds()`/`export_stdio_kinds()` return `["stdio.json"]` only. The real declaration is the schema's (`:420-422`), and `CIO/🧪️tests/🔬️formats/🟦️.ts:33-38` checks that one against the fixture, not the io root list.

---

## 2. process3d (solid family)

Key facts: export is `exportModel` with options step, obj, stl, glb (`PED/🦀️.rs:490-496`, default step). Solid codecs are the framework's `semio_framework_3d_brep_engine_solid_exchange` behind a local enum (`PIO/🦀️.rs:146, 165-209, 249-252, 363-366`). The stdio crates are used only for format descriptors (`PIO/🦀️.rs:222-235`). Only json and txt have leaves.

| Cell | Impl | Decl | Reach | Tests | Drops |
|---|---|---|---|---|---|
| STEP I | bridge, real: `PIO/🦀️.rs:363` (`StepSolidImporter`) via `import_process3d_model` (`:348`) | S n (json only, `PIO/🧬️schema/📸️snapshot/🦀️.rs:103`); IO n; ED y (`PED/🦀️.rs:379` via `process3d_model_import_stdio_kinds`, `PIO/🦀️.rs:287`) | y, `PIO/🦀️.rs:282` accept via `PED/🎮️commands/📤️media/🦀️.rs:59-61` | not checked | not checked |
| STEP E | bridge, real: `PIO/🦀️.rs:249-266` (`StepMetresSolidExporter`); no leaf | S n; IO n; ED y (`PED/🦀️.rs:378`) | y, `PED/🦀️.rs:490-496`, command `PED/🦀️.rs:170` | refusal only: `PED/🎮️interaction-behavior/🧵️commands.rs:107-116`; output bytes not validated | not checked |
| glTF/glb I | bridge, real: `PIO/🦀️.rs:366` (`GlbSolidImporter`); no leaf | ED y (`stdio.gltf` via `:276`); S n | y, accept `.glb` | not checked | not checked |
| glTF/glb E | bridge, real: `PIO/🦀️.rs:239-246` (`GlbExporter`, framework mesh_io); no leaf | ED y (option "glb", `PED/🦀️.rs:495`) | y | `PIO/🦀️.rs:607-608` (descriptor only) | not checked |
| OBJ I | bridge, real: `PIO/🦀️.rs:364` | ED y | y, `.obj` | not checked | not checked |
| OBJ E | bridge, real: `PIO/🦀️.rs:250`; no leaf | ED y (`:378`, `:493`) | y | refusal only (`commands.rs:107-116`) | not checked |
| STL I | bridge, real: `PIO/🦀️.rs:365` | ED y | y, `.stl` | not checked | not checked |
| STL E | bridge, real: `PIO/🦀️.rs:251`; no leaf | ED y (`:494`) | y | refusal only | not checked |
| PLY I / E | **missing** | n | n | none | n/a |
| DWG I / E | **missing** | n | n | none | n/a |
| DXF I / E | **missing** | n | n | none | n/a |
| JSON I | leaf `PIO/📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs:8-17` (real JSON via `parse_json_text`); mounted `PIO/🦀️.rs:31` | S y (`:103`); IO y | y, `.json` (`PIO/🦀️.rs:274`) | not checked | not checked |
| JSON E | leaf `PIO/📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs:9-17` (real JSON, serde) | S y (`:102`); IO y | n (not in exportModel options) | not checked | not checked |
| PNG E | **missing** | n | n | none | n/a |

Decl note: three declarations disagree. Schema `PIO/…/🧬️schema/📸️snapshot/🦀️.rs:102-103` says json only. Io root `PIO/🦀️.rs:77-82` says json and txt. Editor says step, obj, stl, gltf export and step, obj, stl, gltf, json, txt import.

---

## 3. generation3d (solid family)

Key facts: export roster `GIO/🦀️.rs:61-69` (stl, obj, ply, gltf, las, dwg, txt), import roster `GIO/🦀️.rs:77-86` (stl, obj, ply, gltf, dwg, json, txt). Picker accept `GIO/🦀️.rs:134`; command `GED/🎮️commands/📂️import-document-request/🦀️.rs:49-56`, export `GED/🎮️commands/📤️export-document/🦀️.rs:51-68`. Leaves are mounted through their own Cargo packages (`…/📥️import/📦️packages/🦀️rust`, `…/📤️export/📦️packages/🦀️rust`), which is fine. The round-trip suite is `GIO/🧪️tests/🔁️round-trip/🦀️.rs`. Its Python "second implementation" (`…/🧪️tests/🚪️io-procedural-3d-1/🐍️.py`) is written by the project, not a third-party library.

| Cell | Impl | Decl | Reach | Tests | Drops |
|---|---|---|---|---|---|
| STEP I / E | **missing** | n | n | none | n/a |
| glTF I | leaf real, 318 lines: `GIO/📥️import/🧩️deserializers/🗿️artifacts/🧊️gltf/🔖️2.0/✳️any/🦀️.rs`; mounted `GIO/📥️import/🦀️.rs:74` | S y (`GIO/…/🧬️schema/🦀️.rs:317`); IO y (`GIO/🦀️.rs:7`) | y, `GIO/🦀️.rs:77-86` → picker `import-document-request` | not checked | a mesh cannot carry the flow graph; not checked whether refused with a diagnostic |
| glTF E | leaf real, 301 lines: `GIO/📤️export/🧵️serializers/🗿️artifacts/🧊️gltf/🔖️2.0/✳️any/🦀️.rs` | S y (`:316`); IO y (`:12`) | y, `GIO/🦀️.rs:65` ("gltf") | round trip `GIO/🧪️tests/🔁️round-trip/🦀️.rs:207`; no third-party | evaluated geometry only: flow graph and history lost (documented in the txt leaf header) |
| glb I / E | **missing** (only the `.gltf` row exists, `GIO/🦀️.rs:65, 79`) | n | n | none | n/a |
| OBJ I | leaf real, 120 lines: `…/📥️import/…/🗿️obj/🔖️3.0/✳️any/🦀️.rs` | S y; IO y | y, `GIO/🦀️.rs:79` | not checked on import | mesh only |
| OBJ E | leaf real, 24 lines: `…/📤️export/…/🗿️obj/…/🦀️.rs` | S y; IO y | y, `:63` | round trip `🔁️round-trip/🦀️.rs:203`; project Python `🚪️io-procedural-3d-1/🐍️.py` (`:267`) | mesh only |
| STL I | leaf real, 46 lines: `…/🔺️stl/🔖️ascii/✳️any/🦀️.rs` | S y; IO y | y, `:62` | round trip `:201`; project Python `:261` | mesh only |
| STL E | leaf real, 30 lines: `…/📤️export/…/🔺️stl/…/🦀️.rs` | S y; IO y | y, `:62` | round trip `:201`; project Python `:261` | mesh only |
| PLY I | leaf real, 110 lines: `…/🧱️ply/🔖️1.0/✳️any/🦀️.rs` | S y; IO y | y, `GIO/🦀️.rs:64` | not checked on import | mesh only |
| PLY E | leaf real, 21 lines: `…/📤️export/…/🧱️ply/…/🦀️.rs` | S y; IO y | y | round trip `:205`; project Python `:275` | mesh only |
| DWG I | leaf real, 50 lines: `…/📥️import/…/🖊️dwg/🔖️ac1018/✳️any/🦀️.rs` | S y; IO y | y, `:67`, `:79` | not checked | mesh only |
| DWG E | leaf real, 40 lines: `…/📤️export/…/🖊️dwg/🔖️ac1018/…/🦀️.rs`. **Version drift**: leaf is AC1018 (its comment says R2004), but the roster row claims `s.stdio.dwg.standard.ac1024` (`GIO/🦀️.rs:67`) | S y; IO y | y, label "DWG" | round trip `:211` | mesh only; version mismatch |
| DXF I / E | **missing** | n | n | none | n/a |
| JSON I | leaf real, 18 lines: `…/📥️import/…/🔣️json/…/🦀️.rs` | S y; IO y | y (import roster, `GIO/🦀️.rs:83`) | not checked | not checked |
| JSON E | leaf real, 21 lines: `…/📤️export/…/🔣️json/…/🦀️.rs` (`write_json_pretty`) | **n** (absent from S and IO export lists) | **n**: absent from roster; `GIO/🦀️.rs:12-14` says generation2d owns the json/png export claims | none | n/a |
| PNG E | **missing** for this artifact (export claim owned by generation2d, per `GIO/🦀️.rs:9-10`) | n | n | none | n/a |

---

## 4. lowpoly (mesh family)

Key facts: the editor has one export command, `exportMesh`, with options glb, obj, ply, stl, dwg, las, png (`LED/📋️manifest/🦀️.rs:147-158`). Import accepts `.glb .gltf .obj .ply .stl .zip .dwg` (`LIO/🔀️exchange/🦀️.rs:11`; picker `LED/🎮️commands/📤️media/🦀️.rs:26-27, 126-129`). Dispatch is `LIO/🔀️exchange/🦀️.rs:33-38` (import) and `:81-118` (export). Manifest labels state what each format drops (`LED/📋️manifest/🦀️.rs:149-158`). Tests use third-party oracles: `gltf` crate, `tobj`, `stl_io`, `ply-rs`, and Pillow (see the test column).

| Cell | Impl | Decl | Reach | Tests | Drops |
|---|---|---|---|---|---|
| glTF/glb I | leaf real, 279 lines: `LIO/📥️import/🧩️deserializers/🗿️artifacts/🧊️gltf/🔖️2.0/✳️any/🦀️.rs`; mounted `LIO/🦀️.rs:80`; dispatch `exchange:36` | S y (`💠️…/🧬️schema/📸️snapshot/🦀️.rs:280`); IO y (`LIO/🦀️.rs:221`) | y, `LED/🎮️commands/📤️media/🦀️.rs:126-129` | unit `LIO/🧪️tests/🔬️unit/🦀️.rs:301` (hierarchy kept), `:363` (node forests) | scene graph flattened where not a hierarchy; not checked further |
| glTF/glb E | leaf real, 148 lines: `…/📤️export/…/🧊️gltf/…/🦀️.rs`; dispatch `exchange:91` | S y (`:279`); IO y (`:224`) | y, option "glb" (`LED/📋️manifest/🦀️.rs:149`), `exportMesh` (`LED/🎮️commands/📤️media/🦀️.rs:104-106`) | unit `LIO/🧪️tests/🔬️unit/🦀️.rs:74`, `:90` (**third-party `gltf` crate**) | none listed: manifest says keeps names, transforms, normals, UVs, colours, paint |
| OBJ I | leaf real, 150 lines: `…/🗿️obj/🔖️3.0/…`; dispatch `exchange:33` | S y; IO y | y, accept `.obj` | unit `:74` (own round trip) | not checked |
| OBJ E | leaf real, 111 lines; dispatch `exchange:92-97` (bundle with textures) | S y; IO y | y, option "obj" (`manifest:150`) | unit `:104` (**third-party `tobj`**), `:74` | no transforms (manifest:150 label, no runtime diagnostic) |
| STL I | leaf real, 57 lines: `…/🔺️stl/…`; dispatch `exchange:35` | S y; IO y | y, accept `.stl` | not checked for foreign input | not checked |
| STL E | leaf real, 39 lines; dispatch `exchange:102`; `stl-binary` dispatched but not offered | S y; IO y | y, option "stl" (ASCII, `manifest:153`) | unit `:118` (**third-party `stl_io`**) | triangles only; no names, UVs, colours, paint (label) |
| PLY I | leaf real, 118 lines: `…/🧱️ply/…`; dispatch `exchange:34`; accept `.ply` | S y; IO y | y | not checked for foreign input | not checked |
| PLY E | leaf real, 108 lines; `ply-binary` dispatched, option is ASCII only (`manifest:151`) | S y; IO y | y | unit `:128` (**third-party `ply-rs`**) | no names, transforms (label) |
| LAS I | **declared but missing**: no leaf, no dispatch | S y (`:280` "las") | n | none | n/a |
| LAS E | leaf real, 68 lines: `…/☁️las/…`; dispatch `exchange:114` | S y (`:279`); IO y | y, option "las" (`manifest:156`) | `every_offered_format_exports_the_fixture` `:185` (own; no third-party LAS reader) | points only, no faces or paint (label) |
| DWG I | leaf real, 38 lines: `…/🖊️dwg/🔖️ac1024/…`; dispatch `exchange:37` | S y (`:280`); IO y | y, accept `.dwg` | not checked | not checked |
| DWG E | leaf real, 35 lines; dispatch `exchange:103-113` | S y; IO y | y, option "dwg" (`manifest:155`) | `:185` (own reader, no third-party) | single triangle mesh; no names, UVs, paint (label) |
| DXF I / E | **missing** | n | n | none | n/a |
| JSON I | leaf real, 23 lines: `…/🔣️json/…` (`parse_json_text`) | S y (`:280`); IO y | **n**: no `.json` in accept | unit `:54` (own) | n/a |
| JSON E | leaf real, 18 lines (`write_json_pretty`) | S y (`:279`); IO y | **n**: not in options; only `importSnapshotJson` paste (`manifest:74`) | unit `:54` (own) | n/a |
| PNG I | **declared but missing**: no leaf, no dispatch | S y (`:280` "png") | n | none | n/a |
| PNG E | leaf real, 33 lines: `…/📷️png/🔖️1.2/…`; dispatch `exchange:103-115` | S y (`:279`); IO y | y, option "png" (`manifest:157`) | feature `LIO/🧪️tests/📷️io-lowpoly-png-1/🥒️.feature` + **Pillow oracle** `…/🐍️.py:11` | "a shaded picture, not a model" (label) |

---

## 5. remodeling (mesh family)

Key facts: the editor exposes one export, "Export Mesh", as glb (`RED/📜️manifest/🦀️.rs:91`), delegated to the framework media export (whether it calls the gltf leaf: not checked). It has no mesh import at all. The only imports are photos, frames and video (`RED/🎮️commands/🎞️import-frames/🦀️.rs:44`, `RED/🎮️commands/🎥️import-video/🦀️.rs:35`). `remodeling_io()` declares empty format lists (`RED/🔌️io-and-commands/🦀️.rs:28-30`). Leaves are mounted through their Cargo packages (`RIO/📥️import/📦️packages/🦀️rust/🦀️.rs:26-110`, `RIO/📤️export/📦️packages/🦀️rust/🦀️.rs:26-110`, both workspace members, root `Cargo.toml:35-36`).

Every leaf below is unreachable from the editor, so Reach is **n** unless noted.

| Cell | Impl | Decl | Reach | Tests | Drops |
|---|---|---|---|---|---|
| glTF/glb I | leaf real, 36 lines: `RIO/📥️import/🧩️deserializers/🗿️artifacts/🧊️gltf/🔖️2.0/…/🦀️.rs` | S y (`📸️remodel/…/🧬️schema/🦀️.rs:32`); IO y (`RIO/🦀️.rs:52`) | n | unit `RIO/🧪️tests/🔬️io/🦀️.rs:173` (own) | not checked |
| glTF/glb E | leaf real, 27 lines: `…/📤️export/…/🧊️gltf/…/🦀️.rs` | S y (`:31`); IO y (`:55`) | **y, but only as glb** via "Export Mesh" (`RED/📜️manifest/🦀️.rs:91`); leaf use not checked | `RIO/🧪️tests/🔬️io/🦀️.rs:173` | not checked |
| OBJ I | leaf real, 37 lines | S y; IO y | n | `RIO/🧪️tests/🔬️io/🦀️.rs:98` (own fixture replay) | not checked |
| OBJ E | leaf real, 26 lines | S y; IO y | n | `RIO/🧪️tests/🔬️io/🦀️.rs:114` (own) | not checked |
| STL I | leaf real, 35 lines | S y; IO y | n | `:123` (own) | not checked |
| STL E | leaf real, 26 lines | S y; IO y | n | `:165` (own) | not checked |
| PLY I | leaf real, 38 lines | S y; IO y | n | `:68` (own) | not checked |
| PLY E | leaf real, 26 lines | S y; IO y | n | `:59`, `:232` (own) | not checked |
| LAS I | leaf real, 36 lines | S y; IO y | n | `:78` (own) | not checked |
| LAS E | leaf real, 25 lines | S y; IO y | n | `:78`, `:92`, `:243` (header bytes, own) | not checked |
| DWG I / E | **missing** | n | n | none | n/a |
| DXF I / E | **missing** | n | n | none | n/a |
| JSON I | leaf real, 42 lines | S y; IO y | n | `:202` (own) | not checked |
| JSON E | leaf real, 23 lines | S y; IO y | n | `:202` (own) | not checked |
| PNG I | leaf real, 33 lines (import-frames uses the images engine, not checked whether it reaches this leaf) | S y; IO y | n | `:183` (own) | not checked |
| PNG E | leaf real, 28 lines | S y; IO y | n | `:268` (own) | not checked |

No third-party oracle for any remodeling format.

---

## 6. gisterrain (mesh family)

Key facts: the editor has no mesh or point-cloud file command. Exports are the elevation grid (JSON) and GeoJSON (`GZED/🦀️.rs:181-185, 636-638`). Imports are GeoJSON (`.geojson,.json`, `GZED/🦀️.rs:757`) and ESRI ASCII grid (`.asc`, `GZED/🦀️.rs:758`, `GZED/🎮️commands/📥️import-elevation/🦀️.rs:20`). The leaves are not mounted by the io folder itself. The artifact root re-exports them from other crates (`🌍️gis/🗿️artifacts/🏔️gisterrain/🦀️.rs:197-219`): `💡️inferences` and `🧬️schema` packages, and the **test crate** `🧬️schema/🧪️tests/🔬️relocated-engine/📦️packages/🦀️rust`, via mirrors (`…/🪞️mirror/🦀️.rs:81-126`). That test crate is a normal dependency of the editor package (`GZED/📦️packages/🦀️rust/Cargo.toml:65`) and the artifact package depends on it (`…/📦️packages/🦀️rust/Cargo.toml:22`).

| Cell | Impl | Decl | Reach | Tests | Drops |
|---|---|---|---|---|---|
| glTF/glb I | **missing** | n | n | none | n/a |
| glTF/glb E | leaf, 19 lines: `GZIO/📤️export/🧵️serializers/🗿️artifacts/🧊️gltf/🔖️2.0/…/🦀️.rs`, served from the test crate | IO y (`GZIO/🦀️.rs:10`) | **n** | unit `GZIO/🧪️tests/🔬️unit/🦀️.rs:29` (**third-party `gltf` crate**, test-only) | not checked |
| OBJ I / STL I / PLY I / LAS I | **missing** | n | n | none | n/a |
| OBJ E / STL E / PLY E / LAS E | leaves, 19 lines each (`…/🗿️obj`, `…/🔺️stl`, `…/🧱️ply`, `…/☁️las`) | IO y (`:10`) | **n** | `GZIO/🧪️tests/🔬️unit/🦀️.rs:52` (`mesh_formats_carry_the_sampled_surface`, which formats not checked) | not checked |
| DWG I / E, DXF I / E | **missing** | n | n | none | n/a |
| JSON I | leaf, 18 lines: `…/📥️import/…/🔣️json/…/🦀️.rs` | IO y (`GZIO/🦀️.rs:4`) | partial: `.json` GeoJSON picker (`GZED/🦀️.rs:757`); route to this leaf not checked | not checked | not checked |
| JSON E | leaf, 17 lines (`…/📤️export/…/🔣️json/…`) | **n** (absent from IO export list `:10`) | n | none | n/a |
| PNG E | **missing** | n | n | none | n/a |

---

## 7. Ranked gap list

1. **cad `json` leaves are not JSON.** Export prints and import parses the semio DSL (`CIO/📤️export/…/🔣️json/…/🦀️.rs:12-14`, `CIO/📥️import/…/🔣️json/…/🦀️.rs:12-14`), and the io registry labels that text `s.stdio.json` (`CIO/🦀️.rs:161-168`). Broken payload labelling. Fix: serialize real JSON through the stdio json leaf.
2. **gisterrain production depends on a test crate.** The artifact package depends on `…/🧬️schema/🧪️tests/🔬️relocated-engine` for its gltf and obj export path (`🌍️gis/🗿️artifacts/🏔️gisterrain/📦️packages/🦀️rust/Cargo.toml:22`, `🦀️.rs:218-219`). Structural defect; move the leaves into a real package.
3. **gisterrain has no mesh file I/O in the editor.** All seven export leaves (gltf, obj, stl, ply, las, txt, json) are unreachable. Mesh import is missing entirely.
4. **remodeling has no mesh import in the editor and exports only glb.** Eight import and seven export leaves are unreachable (`RED/📜️manifest/🦀️.rs:91`; `RED/🎮️commands/🎞️import-frames/🦀️.rs:44`). `remodeling_io()` declares empty format lists (`RED/🔌️io-and-commands/🦀️.rs:28-30`).
5. **Declared but not implemented.** lowpoly declares LAS and PNG import (`💠️…/🧬️schema/📸️snapshot/🦀️.rs:280`) with no leaf and no dispatch (`LIO/🔀️exchange/🦀️.rs:33-38`). A user could never import them; the declaration is a lie.
6. **Solid codecs live outside the leaves.** cad's STEP, OBJ, STL, glTF, DWG (`CIO/🦀️.rs:315-420`) and process3d's STEP, OBJ, STL, GLB (`PIO/🦀️.rs:238-368`, framework solid_exchange) have no leaves, so the plan's "compose the stdio artifact, never reimplement" rule is violated. process3d's tests only check refusal of unknown formats (`PED/🎮️interaction-behavior/🧵️commands.rs:107-116`).
7. **Declaration lists disagree in all six artifacts.** cad io root says json only, schema says six formats (`CIO/🦀️.rs:54-58` vs `…/🧬️schema/📸️snapshot/🦀️.rs:420-422`); process3d has three conflicting lists; generation3d io root has txt, schema does not; gisterrain's list lacks json export. The only test that compares lists (`CIO/🧪️tests/🔬️formats/🟦️.ts:33-38`) reads the schema, so the io root's stale list is never caught. `every_declared_export_kind_has_a_solid_export_route` (`CIO/🧪️tests/🔬️unit/🦀️.rs:212-222`) skips json, so it is vacuous for json.
8. **Missing formats across the matrix.** PLY and DWG are missing for cad and process3d. DXF is missing for every artifact in scope. PNG export is missing for cad, process3d and gisterrain, and for generation3d it is owned by generation2d. cad's test asserts png absent (`CIO/🧪️tests/🔬️formats/🟦️.ts:14-18`), which contradicts the plan's png E target. A decision is needed.
9. **Third-party oracles are missing for most cells.** Only lowpoly (`gltf`, `tobj`, `stl_io`, `ply-rs`, Pillow) and gisterrain (`gltf`) have them. generation3d's "second implementation" is project-written Python. cad, process3d and remodeling have none for STEP, OBJ, STL, DWG or LAS.
10. **Silent loss and version drift.** cad's solid export skips solids that fail to tessellate, drops curve-only items for non-STEP formats, and empties materials, UVs and colours (`CIO/🦀️.rs:265-276, 315-327`). generation3d's mesh exports drop the flow graph and history (documented only in a leaf comment). generation3d's DWG leaf is AC1018 while its roster claims AC1024 (`GIO/🦀️.rs:67`).

## Broken or unmounted

- No leaf is unmounted. Every io leaf is reached by a `#[path]`, a Cargo package root, or an artifact-root re-export. Two cases need care: generation3d's import and export roots are reached only through their own packages, and gisterrain's leaves are reached only through mirrors in a test crate (item 2).
- Stale comments: generation3d's txt leaf headers still say "txt export/import not yet implemented" (`GIO/📤️export/…/🔤️txt/…/🦀️.rs:4`, `GIO/📥️import/…/🔤️txt/…/🦀️.rs:4`), but the code implements both.
- The cad `json` leaves are mounted and composed, but the payload is DSL (item 1).

## Not checked

- No build or test run (read-only audit).
- Whether gisterrain's and remodeling's framework export paths call the leaves.
- Import tests for process3d, cad GLB, generation3d gltf and dwg, and lowpoly's foreign-file imports.
- Drops for remodeling and gisterrain, and for process3d and cad import directions.
- Whether `exportModel`/`exportDocument`/`exportMesh` emit a diagnostic when data is lost.
