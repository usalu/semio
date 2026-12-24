# 🧭 Audit: s.stdio.semio@v1 subset hubs (import/export edges)

Read-only audit. No source, build or git state was changed. Paths are relative to `/Users/ueli/Documents/semio`.

Shorthand used below:
- `SUB` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets`
- `COMP` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🧩️composition`
- `IOM` = `🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/🧭️io-mechanism/🦀️.rs`
- `CE` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🚪️io/🦀️.rs` (ComposerEntry constructors)
- `CR` = `🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📇️composer-entries/🦀️.rs` (`register_composer_entries`)

## 0. Mechanism findings (what decides "registered")

| Question | Finding | Evidence |
|---|---|---|
| Does any subset register an `IoEntry` in `io_mechanism`? | No. | `grep IoEntry` / `io_register` over all `SUB` non-test code: no hits. The only `io_register` callers are the plugin declaration commit (`🔌️plugin/🧩️extension/🛬️lifted/🌳️tree/🦀️.rs:120`), fed by `subset.io.entries`, and no subset supplies it. |
| How do subset edges register? | Only through the old composer registry: `ComposerEntry` rows via `serializer_entry_of` / `deserializer_entry_of` (`CE`), published by `register_composer_entries` (`CR`). | Each `🚪️io/📥️import/🦀️.rs` and `📤️export/🦀️.rs` exports `CONVERSION = SemioConversion { declare, register }`; `register()` calls `register_composer_entries(entries())`; `declare()` calls `builder.composers(semio_written(entries()))`. |
| Which function runs the registration? | `CONVERSION.register` in each import/export leaf file (`register_composer_entries`), and `CONVERSION.declare` (`ArtifactDeclarationBuilder::composers`) on the declaration path. Both end in the composer registry. | `🚪️io/📥️import/🦀️.rs` and `🚪️io/📤️export/🦀️.rs` of each subset. Subset `io/🦀️.rs` header: "W1b: structure only". `🖥️host/🔀️workflow/🦀️.rs:625`: "no subset has migrated onto `declare_artifact`/`io_register` yet". |
| Does `io_route` see subset edges? | No. `io_route` resolves only over the `io_mechanism` registry plus synthesized native <-> sqlite-snapshot hops. | `IOM` `io_route` (~line 519), `supplemental_snapshot_entry`. |
| Multi-hop via composer graph? | Code exists (host `io-router` builds an `IoKey` graph from composer roster, max 3 hops, `resolve_io_route`). Runtime execution of a multi-hop route was NOT verified. | `🖥️host/🧭️routers/🚪️io-router/🦀️.rs`. Unconfirmed at runtime. |
| Fidelity per edge | Not declared. `ComposerEntry` has no fidelity field. The new `IoEntry` requires `fidelity`, but no subset emits one. Fidelity column below is "undeclared" unless a leaf doc states loss. | `CE`: `ComposerEntry { writes, reads, compose }`. |

Direction convention (verified on sample leaves): import = foreign `FROM` -> subset `INTO`; export = subset `FROM` -> foreign `INTO`. Subset dialect is `s.stdio.semio@v1/<subset>`.

## 1. Subset dialects and snapshot types

| Subset | Dialect | Snapshot type and fields (from `🧬️schema/📸️snapshot/🦀️.rs`) |
|---|---|---|
| animation | `s.stdio.semio@v1/animation` | `SemioAnimationSnapshot { schema, timelines }` |
| audio | `s.stdio.semio@v1/audio` | `SemioAudioSnapshot { schema, sample_rate, format, channels, tags }` |
| base | (none; aggregator) | `SemioSnapshot { schema, subset: SemioSubsetSnapshot }` |
| brep | `s.stdio.semio@v1/brep` | `SemioBrepSnapshot { schema, vertices, edges, loops, faces, shells, solids, coedges, next_label }` |
| cad | `s.stdio.semio@v1/cad` | `SemioCadSnapshot { schema, layers, blocks, entities }` |
| document | `s.stdio.semio@v1/document` | `SemioDocumentSnapshot { schema, styles, images, blocks }` |
| drawing | `s.stdio.semio@v1/drawing` | `SemioDrawingSnapshot { schema, canvas, styles, layers }` |
| flow | `s.stdio.semio@v1/flow` | `SemioFlowSnapshot { schema, nodes, edges }` |
| graph | `s.stdio.semio@v1/graph` | `SemioGraphSnapshot { schema, nodes, edges }` |
| image | `s.stdio.semio@v1/image` | `SemioImageSnapshot { schema, width, height, colorspace, bit_depth, frames, icc, metadata }` |
| kit | `s.stdio.semio@v1/kit` | `SemioKitSnapshot { schema, types, designs, objects, models, properties, representations }` (objects/models/properties are `ArtifactChild`) |
| mesh | `s.stdio.semio@v1/mesh` | `SemioMeshSnapshot { schema, meshes, materials, textures }` |
| model | `s.stdio.semio@v1/model` | `SemioModelSnapshot { schema, spatial, elements, relations }` |
| object | `s.stdio.semio@v1/object` | `SemioObjectSnapshot { schema, transform, brep, mesh, properties }` (children are `ArtifactChild`) |
| presentation | `s.stdio.semio@v1/presentation` | `SemioPresentationSnapshot { schema, masters, layouts, slides }` |
| table | `s.stdio.semio@v1/table` | `SemioTableSnapshot { schema, columns, rows }` |
| text | `s.stdio.semio@v1/text` | `SemioTextSnapshot { schema, runs }` |
| value | `s.stdio.semio@v1/value` | `SemioValueSnapshot { schema, root, nodes }` |
| video | `s.stdio.semio@v1/video` | `SemioVideoSnapshot { schema, streams }` |

## 2. Import and export edges (foreign <-> subset), with registration

Path prefix for every leaf: `SUB/<subset>/🚪️io/`. Leaves are `📥️import/🧩️deserializers/...` or `📤️export/🧵️serializers/...` `/🦀️.rs`, shortened below to `<dir>/<artifact>/<version>`.
Registration column: "composer-only" = in `entries()` and registered by `CONVERSION.register` through `register_composer_entries`; "neither" = leaf exists but is not in `entries()`.
Fidelity column: "undeclared" for all rows unless noted.

| Subset | Dir | Foreign dialect | Leaf (shortened) | Impl | Registry | Registering fn | Fidelity |
|---|---|---|---|---|---|---|---|
| animation | import | s.stdio.gif 89a | `import/.../🎞️gif/🔖️89a` | real | composer-only | `import/🦀️.rs` `register` | undeclared |
| animation | import | s.stdio.gltf 2.0 | `import/.../🧊️gltf/🔖️2.0` | real | composer-only | same | undeclared |
| animation | import | s.stdio.mp4 isobmff | `import/.../🎥️mp4/🔖️isobmff` | real | composer-only | same | undeclared |
| animation | export | s.stdio.gif 89a | `export/.../🎞️gif/🔖️89a` | real | composer-only | `export/🦀️.rs` `register` | undeclared |
| animation | export | s.stdio.gltf 2.0 | `export/.../🧊️gltf/🔖️2.0` | real | composer-only | same | undeclared |
| animation | export | s.stdio.mp4 isobmff | `export/.../🎥️mp4/🔖️isobmff` | real | composer-only | same | undeclared |
| audio | import | s.stdio.mp3 mpeg1-layer3 | `import/.../🎵️mp3/🔖️mpeg1-layer3` | real | composer-only | `import/🦀️.rs` `register` | undeclared |
| audio | import | s.stdio.wav riff-pcm | `import/.../🔊️wav/🔖️riff-pcm` | real | composer-only | same | undeclared |
| audio | export | s.stdio.mp3 mpeg1-layer3 | `export/.../🎵️mp3/🔖️mpeg1-layer3` | real | composer-only | `export/🦀️.rs` `register` | undeclared |
| audio | export | s.stdio.wav riff-pcm | `export/.../🔊️wav/🔖️riff-pcm` | real | composer-only | same | undeclared |
| brep | import | s.stdio.step ap214 | `import/.../📐️step/🔖️ap214` | real (412 lines) | composer-only | `import/🦀️.rs` `register` | undeclared |
| brep | export | s.stdio.step ap214 | `export/.../📐️step/🔖️ap214` | real (292 lines) | composer-only | `export/🦀️.rs` `register` | undeclared |
| cad | import | s.stdio.dxf r12 | `import/.../🔄️dxf/🔖️r12` | real | composer-only | `import/🦀️.rs` `register` | undeclared |
| cad | import | s.stdio.dwg ac1024 | `import/.../🖊️dwg/🔖️ac1024` | real | composer-only | same | undeclared |
| cad | import | s.stdio.step ap214 | `import/.../📐️step/🔖️ap214` | real; doc: "Honest lossy/unsupported points" | composer-only | same | undeclared (doc: lossy) |
| cad | export | s.stdio.dxf r12 | `export/.../🔄️dxf/🔖️r12` | real | composer-only | `export/🦀️.rs` `register` | undeclared |
| cad | export | s.stdio.dwg ac1024 | `export/.../🖊️dwg/🔖️ac1024` | real | composer-only | same | undeclared |
| cad | export | s.stdio.step ap214 | `export/.../📐️step/🔖️ap214` | real | composer-only | same | undeclared |
| document | import | s.stdio.docx ecma-376 | `import/.../📜️docx/🔖️ecma-376` | real | composer-only | `import/🦀️.rs` `register` | undeclared |
| document | import | s.stdio.md commonmark | `import/.../📝️md/🔖️commonmark` | real | composer-only | same | undeclared |
| document | import | s.stdio.txt utf-8 | `import/.../🔤️txt/🔖️utf-8` | real | composer-only | same | undeclared |
| document | import | s.stdio.pdf 1.7 | `import/.../📖️pdf/🔖️1.7` | real | composer-only | same | undeclared |
| document | export | s.stdio.docx ecma-376 | `export/.../📜️docx/🔖️ecma-376` | real | composer-only | `export/🦀️.rs` `register` | undeclared |
| document | export | s.stdio.md commonmark | `export/.../📝️md/🔖️commonmark` | real | composer-only | same | undeclared |
| document | export | s.stdio.txt utf-8 | `export/.../🔤️txt/🔖️utf-8` | real | composer-only | same | undeclared |
| document | export | s.stdio.pdf 1.7 | `export/.../📖️pdf/🔖️1.7` | real | composer-only | same | undeclared |
| drawing | import | s.stdio.svg 1.1 | `import/.../🎨️svg/🔖️1.1` | real (1076 lines) | composer-only | `import/🦀️.rs` `register` | undeclared |
| drawing | import | s.stdio.dxf r12 | `import/.../🔄️dxf/🔖️r12` | real | composer-only | same | undeclared |
| drawing | import | s.stdio.pdf 1.7 | `import/.../📖️pdf/🔖️1.7` | real | composer-only | `drawing_pdf_import` `register` (`📖️pdf/.../✳️any/🦀️.rs:75`) | undeclared |
| drawing | import | s.stdio.dwg ac1024 | `import/.../🖊️dwg/🔖️ac1024` | real, used by `decode_drawing` only | neither | not in `entries()` | undeclared |
| drawing | export | s.stdio.svg 1.1 | `export/.../🎨️svg/🔖️1.1` | real | composer-only | `export/🦀️.rs` `register` | undeclared |
| drawing | export | s.stdio.dxf r12 | `export/.../🔄️dxf/🔖️r12` | real | composer-only | same | undeclared |
| drawing | export | s.stdio.png 1.2 | `export/.../📷️png/🔖️1.2` | real (565 lines) | composer-only | same | undeclared |
| drawing | export | s.stdio.pdf 1.7 | `export/.../📖️pdf/🔖️1.7` | real | composer-only | `drawing_pdf_export` `register` (`:392`) | undeclared |
| drawing | export | s.stdio.dwg ac1024 | `export/.../🖊️dwg/🔖️ac1024` | real, used by `encode_drawing` only | neither | not in `entries()` | undeclared |
| flow | import | s.stdio.json rfc8259 | `import/.../🔣️json/🔖️rfc8259` | real (18 error paths) | composer-only | `import/🦀️.rs` `register` | undeclared |
| flow | export | s.stdio.json rfc8259 | `export/.../🔣️json/🔖️rfc8259` | real | composer-only | `export/🦀️.rs` `register` | undeclared |
| image | import | s.stdio.png 1.2 | `import/.../📷️png/🔖️1.2` | real | composer-only | `import/🦀️.rs` `register` | undeclared |
| image | import | s.stdio.jpg jfif-1.01 | `import/.../📸️jpg/🔖️jfif-1.01` | real; cfg `jpg` | composer-only (feature) | same | undeclared |
| image | import | s.stdio.gif 89a | `import/.../🎞️gif/🔖️89a` | real; cfg `gif` | composer-only (feature) | same | undeclared |
| image | import | s.stdio.bmp v3 | `import/.../🪟️bmp/🔖️v3` | real; cfg `bmp` | composer-only (feature) | same | undeclared |
| image | import | s.stdio.tiff 6.0 | `import/.../🖼️tiff/🔖️6.0` | real; cfg `tiff` | composer-only (feature) | same | undeclared |
| image | export | s.stdio.png 1.2 | `export/.../📷️png/🔖️1.2` | real | composer-only | `export/🦀️.rs` `register` | undeclared |
| image | export | jpg / gif / bmp / tiff | `export/.../` (as import) | real; cfg-gated | composer-only (feature) | same | undeclared |
| mesh | import | s.stdio.gltf 2.0 | `import/.../🎬️gltf/🔖️2.0` | real (22 error paths) | composer-only | `import/🦀️.rs` `register` | undeclared |
| mesh | import | s.stdio.stl ascii | `import/.../🔺️stl/🔖️ascii` | real | composer-only | same | undeclared |
| mesh | import | s.stdio.obj 3.0 | `import/.../🧊️obj/🔖️3.0` | real | composer-only | same | undeclared |
| mesh | import | s.stdio.ply 1.0 | `import/.../🧱️ply/🔖️1.0` | real | composer-only | same | undeclared |
| mesh | import | s.stdio.las 1.0 | `import/.../☁️las/🔖️1.0` | real | composer-only | same | undeclared |
| mesh | import | s.stdio.dwg ac1024 | `import/.../🖊️dwg/🔖️ac1024` | real, cfg `dwg`, used by `decode_mesh` only | neither | not in `entries()` | undeclared |
| mesh | export | s.stdio.gltf 2.0 | `export/.../🎬️gltf/🔖️2.0` | real | composer-only | `export/🦀️.rs` `register` | undeclared |
| mesh | export | s.stdio.stl ascii | `export/.../🔺️stl/🔖️ascii` | real (refuses unsupported) | composer-only | same | undeclared |
| mesh | export | s.stdio.obj 3.0 | `export/.../🧊️obj/🔖️3.0` | real (refuses unsupported) | composer-only | same | undeclared |
| mesh | export | s.stdio.ply 1.0 | `export/.../🧱️ply/🔖️1.0` | real (refuses unsupported) | composer-only | same | undeclared |
| mesh | export | s.stdio.las 1.0 | `export/.../☁️las/🔖️1.0` | real | composer-only | same | undeclared |
| mesh | export | s.stdio.png 1.2 | `export/.../📷️png/🔖️1.2` | real (via mesh->drawing->png); cfg `png` | composer-only (feature) | same | undeclared |
| mesh | export | s.stdio.dwg ac1024 | `export/.../🖊️dwg/🔖️ac1024` | real, cfg `dwg`, used by `SemioMeshFormat::Dwg` only | neither | not in `entries()` | undeclared |
| model | import | s.stdio.ifc 4 | `import/.../🏗️ifc/🔖️4` | real (206 lines) | composer-only | `import/🦀️.rs` `register` | undeclared |
| model | import | s.stdio.bcf 2.1 | `import/.../💬️bcf/🔖️2.1` | real | composer-only | same | undeclared |
| model | export | s.stdio.ifc 4 | `export/.../🏗️ifc/🔖️4` | real (320 lines) | composer-only | `export/🦀️.rs` `register` | undeclared |
| model | export | s.stdio.bcf 2.1 | `export/.../💬️bcf/🔖️2.1` | real | composer-only | same | undeclared |
| presentation | import | s.stdio.pptx ecma-376 | `import/.../🎞️pptx/🔖️ecma-376` | real; drops placeholder text | composer-only | `import/🦀️.rs` `register` | undeclared (doc: lossy) |
| presentation | export | s.stdio.pptx ecma-376 | `export/.../🎞️pptx/🔖️ecma-376` | real; placeholder emitted empty | composer-only | `export/🦀️.rs` `register` | undeclared (doc: lossy) |
| value | import | s.stdio.json rfc8259 | `import/.../🔣️json/🔖️rfc8259` | real | composer-only | `import/🦀️.rs` `register` | undeclared |
| value | import | s.stdio.xml 1.0 | `import/.../📰️xml/🔖️1.0` | real | composer-only | same | undeclared |
| value | import | s.stdio.csv rfc4180 | `import/.../📊️csv/🔖️rfc4180` | real | composer-only | same | undeclared |
| value | export | s.stdio.json rfc8259 | `export/.../🔣️json/🔖️rfc8259` | real (6 error paths) | composer-only | `export/🦀️.rs` `register` | undeclared |
| value | export | s.stdio.xml 1.0 | `export/.../📰️xml/🔖️1.0` | real (34 error paths) | composer-only | same | undeclared |
| value | export | s.stdio.csv rfc4180 | `export/.../📊️csv/🔖️rfc4180` | real (16 error paths) | composer-only | same | undeclared |
| video | import | s.stdio.mp4 isobmff | `import/.../🎥️mp4/🔖️isobmff` | real | composer-only | `import/🦀️.rs` `register` | undeclared |
| video | import | s.stdio.avi 1.0 | `import/.../📼️avi/🔖️1.0` | real | composer-only | same | undeclared |
| video | export | s.stdio.mp4 isobmff | `export/.../🎥️mp4/🔖️isobmff` | real | composer-only | `export/🦀️.rs` `register` | undeclared |
| video | export | s.stdio.avi 1.0 | `export/.../📼️avi/🔖️1.0` | real | composer-only | same | undeclared |

Totals: 72 composer-only rows when all features are on (animation 6, audio 4, brep 2, cad 6, document 8, drawing 7, flow 2, image 10, mesh 11, model 4, presentation 2, value 6, video 4). Feature-gated rows: image jpg/gif/bmp/tiff, mesh png. Leaves present but not registered: drawing dwg (import, export), mesh dwg (import, export), each reachable only through format-dispatch helpers.

No subset registers an `IoEntry` (io_mechanism) row. Every row above is composer-only or neither.

Subsets with no import/export edges: graph, kit, object, table, text (their `io_entries()` returns `&[]`, see section 4).

## 3. Subset -> subset conversions

| Conversion | Where | Registered? | Verdict |
|---|---|---|---|
| mesh -> drawing projection | `SUB/🔺️mesh/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs:76` `mesh_view_drawing`, used at `:151` (`SemioDrawingToPng::serialize(&mesh_view_drawing(..))`) | No. Internal step of the mesh->png foreign edge. No mesh->drawing edge. | Projection exists as a function only |
| drawing -> image rasterization | none to the `image` subset. `drawing -> png` foreign edge exists (`SUB/🖊️drawing/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2`), registered via `export/🦀️.rs` | Foreign png only, not drawing->image subset | Not a subset edge |
| image -> drawing | none | No | Missing |
| brep -> mesh tessellation | `SUB/🧊️brep/🚪️io/📤️export/🦀️.rs` `export(kernel, shapes, deflection)` -> `kernel.export_mesh(.., DwgExporter)`, and `encode(MeshData)`. Output is DWG bytes, not a mesh snapshot | No. Not in `entries()`; brep export registers STEP only | Missing as subset edge |
| brep <-> cad | none found (cad uses its own STEP leaf) | No | Missing |
| presentation -> document | pptx leaves reuse `DocBlock` types (`pptx/.../🔖️ecma-376/✳️any/🦀️.rs:21/25`) | No edge | Type reuse, not a conversion |
| cad -> drawing, flow -> drawing | only binary/text mutation codecs reuse drawing helpers (`📐️cad/.../💾️binary/🧬️mutations`) | No edge | Not conversions |
| kit/object -> model/brep/mesh/value | `ArtifactChild` containment in schema | No edge | Containment, not conversion |

## 4. Stubs and gaps

| Item | Where | Status |
|---|---|---|
| `todo!` / `unimplemented!` in subset non-test code | `SUB/**` | None found |
| Empty `io_entries()` (composer list `&[]`) | `SUB/🕸️graph/🚪️io/🦀️.rs:75`, `SUB/🧰️kit/🚪️io/🦀️.rs:101`, `SUB/🔤️text/🚪️io/🦀️.rs:76`, `SUB/📊️table/🚪️io/🦀️.rs:77`, `SUB/📦️object/🚪️io/🦀️.rs:101` | Confirmed empty |
| `base` | `SUB/✉️base/🚪️io/🦀️.rs` `io_registry::entries()` | Aggregates per-subset composers (`SemioXComposer`, reads and writes own dialect). No foreign edges |
| Always-error leaves | heuristic scan of all 76 serializer/deserializer leaves | None found with an unconditional `Err`. Refusals exist for unsupported input (mesh stl/obj/ply/dwg, png size checks). Per-leaf correctness NOT verified by running tests (unconfirmed) |
| Lossy leaves (documented) | `SUB/📽️presentation/.../🎞️pptx` (placeholder text dropped), `SUB/📐️cad/.../📐️step/🔖️ap214` import ("Honest lossy/unsupported points") | Documented in leaf docs |
| `composition/🔗️conversions/🔣️.json` vs code | JSON has 28 rows, same 28 as `COMP/🦀️.rs` `ALL`, both built from `SemioConversion` constants | Mismatch: JSON lists brep export `dwg-write`/`dwg-geometry` (not registered: brep export is STEP only); drawing `xml` (no leaf exists); drawing and mesh `dwg` targets (leaves exist, not in `entries()`) |
| `🔗️conversions/🔣️.json` foreign packages | Claims `semio-s-artifact-stdio-<fmt>` packages | Package existence unconfirmed |
| Feature gating defaults | `image` jpg/gif/bmp/tiff, `mesh` png/dwg | Default feature set unconfirmed |

## 5. Biggest gaps

1. No subset-to-subset hub edge exists in any registry. The hub is star-shaped: foreign <-> `s.stdio.semio@v1/<subset>`. Subset conversions like mesh->drawing, brep->mesh, drawing->image, image->drawing are absent as edges. Only the mesh->png internal projection exists as code.
2. No `IoEntry` is registered anywhere. `io_route` (io_mechanism) can only find native <-> sqlite-snapshot hops. Multi-hop hub routes (foreign -> subset -> foreign) exist only in the old `IoKey`/composer graph; runtime use unconfirmed.
3. Fidelity is undeclared on every edge; the new mechanism requires it.
4. Subsets with no working registered edge: graph, kit, object, table, text (and base, aggregator only). The other 13 subsets have at least one edge pair.
5. Conversions JSON and code disagree on brep, drawing (xml, dwg) and mesh (dwg).
6. DWG edges for drawing and mesh are implemented but not registered; DWG cad edges are registered.
7. Feature-gated edges (image formats, mesh png/dwg) need feature checks before claiming availability.
