# 🔎 Audit: stdio format import/export edges (read-only)

Scope: every `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/*` format except `🧿️semio`. The `🧿️semio` hub is used only as the other end of the edges (section 4). Code was read directly; nothing was built or run, and no source was edited.

## 3. Answer: registries relate by no bridge

`io_route` never sees composer entries. The two registries are parallel.

| Registry | Written by | Read by |
|---|---|---|
| IoEntry (io-mechanism) | `io_register`, `🧭️io-mechanism/🦀️.rs:423` (writes `io_mechanism_registry()` only) | `io_route` `🧭️io-mechanism/🦀️.rs:519` → `resolve_route(&registry)` over `io_mechanism_registry()`; `io_entries()` :915 (adds synthesized native↔sqlite hops only) |
| ComposerEntry (composer) | `register_composer_entries`, `📇️composer-entries/🦀️.rs:27` (writes `semio_os_store_codec_registry::composer_registry::io_registry()`) | `io_dispatch` / `resolve` `🌉️compose-dispatch/🦀️.rs`; `list_composer_entries` `📇️composer-entries/🦀️.rs:44`; `io_compose_via` (max 2 hops, :90) |

Points of contact, none of which bridge to `io_route`:
- Declaration commit `📜️declaration/🌳️tree/🦀️.rs:~335-360` and `🧩️extension/🛬️lifted/🌳️tree/🦀️.rs:120`: `subset.io.entries` goes to `io_register`; composers go through `ready-declaration-builder` `composers()` (`📜️declaration/🏗️ready-declaration-builder/🦀️.rs:79`) to the composer registry.
- Every stdio/hub `serializer_entry_of` / `deserializer_entry_of` / `composer_entry_of` (`🔌️plugin/🚪️io/🦀️.rs:81,121,163`) returns a `ComposerEntry`. So the hub's roughly 76 typed serializer/deserializer leaves never become IoEntry edges.
- Plugin host `🔌️plugin/🖥️host/🧭️routers/🚪️io-router/🦀️.rs`: `register_plugin` (:218-270) merges composer rows into IoKey `routes` (used only by compose fallback) and the NEW `list-io-entries` descriptors into a separate `io_entries` graph. `io_routes` (:341-347) resolves only `io_entries`.

Consequence: a multi-hop route across composer edges (e.g. docx → semio/document → md) is not findable by `io_route` or the host `io_routes`. Only `io_dispatch`/`io_compose_via` can use it, with a 2-hop ceiling.

## 1 and 2. Per-format dialects, decoders, edges, registration

Decoder = a composer row `reads → X` (carrier or format bytes → the format's snapshot). Encoder = a registered edge `X → carrier/other`. Stdio composers register no X → bytes edge. The only registered X-out edges are IFC (table below) and the hub's serializers (hub → X). Byte-level `encode_*` functions exist in some subsets but are not registered edges.

DEP = composer `reads` entry that is a container or carrier: `s.stdio.binary`, `s.stdio.txt`, `s.stdio.zip`, `s.stdio.deflate`, `s.stdio.xml`, `s.stdio.json`. The `framework.io.binary` / `framework.io.text` carriers appear only in io-mechanism IFC edges.

Hub read/write: whether a `🧿️semio` subset has a deserializer (read) or serializer (write) with this format as FROM/INTO. Counts are from the 76 `impl ArtifactDeserializer|ArtifactSerializer` in `🧿️semio`.

| Format | Dialect (standard / subset) | Decoder: composer reads | DEP / other edges | Registry | Hub read | Hub write |
|---|---|---|---|---|---|---|
| avi | `s.stdio.avi` / 1.0 / * | avi | none | composer | yes (video) | yes (video) |
| bcf | `s.stdio.bcf` / 2.1 / * | bcf | DEP zip | composer | yes (model) | yes (model) |
| binary | `s.stdio.binary` / raw / * | binary | is the carrier | composer | no | no |
| bmp | `s.stdio.bmp` / v3 / * | bmp | DEP binary | composer | yes (image) | yes (image) |
| csv | `s.stdio.csv` / rfc4180 / * | csv | DEP txt | composer | yes (value) | yes (value) |
| deflate | `s.stdio.deflate` / rfc1950 / * | deflate | DEP binary | composer | no | no |
| docx | `s.stdio.docx` / ecma-376 / *, strict, transitional, base | docx | DEP zip | composer | yes (document) | yes (document) |
| dwg | `s.stdio.dwg` / ac1018, ac1024 / * | dwg | DEP binary | composer | yes (drawing, cad, mesh) | yes (drawing, cad, mesh) |
| dxf | `s.stdio.dxf` / r12 / *, header | dxf | DEP txt | composer | yes (drawing, cad) | yes (drawing, cad) |
| epw | `s.stdio.epw` / energyplus / * | epw (own dialect only) | none | composer | no | no |
| gif | `s.stdio.gif` / 87a, 89a / * | gif | DEP binary | composer | yes (image, animation) | yes (image, animation) |
| gltf | `s.stdio.gltf` / 2.0 / * | gltf | DEP json, DEP binary; IFC edges below | composer + io-mechanism | yes (mesh, animation) | yes (mesh, animation) |
| html | `s.stdio.html` / 5 / * | html (own dialect only) | none | composer | no | no |
| idf | none in code (definition JSON only) | none | none | neither | no | no |
| idml | `s.stdio.idml` / 8.0 / ANY | none (snapshot codec only) | none | neither | no | no |
| ifc | `s.stdio.ifc` / 4, 2x3 (*, base, cv20, sav, cobie), 4x3 (*) | ifc4, ifc2x3 each + txt; ifc4x3 step + txt | see IFC block below | composer + io-mechanism (4x3 exchange) | yes (model) | yes (model) |
| jpg | `s.stdio.jpg` / jfif-1.01 / *, baseline | jpg | DEP binary | composer | yes (image) | yes (image) |
| json | `s.stdio.json` / rfc8259 / *, i-json | json | DEP txt | composer | yes (value, flow) | yes (value, flow) |
| las | `s.stdio.las` / 1.0 / *, header | las | DEP binary | composer | yes (mesh) | yes (mesh) |
| md | `s.stdio.md` / commonmark / * | md | DEP txt | composer | yes (document) | yes (document) |
| mp3 | `s.stdio.mp3` / mpeg1-layer3 / * | mp3 (own dialect only) | none; byte `decode_mp3`/`encode_mp3` exist but are not edges | composer | yes (audio) | yes (audio) |
| mp4 | `s.stdio.mp4` / isobmff / * | mp4 (own dialect only) | none | composer | yes (video, animation) | yes (video, animation) |
| obj | `s.stdio.obj` / 3.0 / *, geometry | obj | DEP txt | composer | yes (mesh) | yes (mesh) |
| pdf | `s.stdio.pdf` / 1.4, 1.7 / *, a, e, h, ua, vt, x | pdf 1.4 / 1.7 | DEP binary, DEP deflate | composer | yes (drawing, document) | yes (drawing, document) |
| ply | `s.stdio.ply` / 1.0 / * | ply | DEP txt | composer | yes (mesh) | yes (mesh) |
| png | `s.stdio.png` / 1.2 / * | png | DEP binary, DEP deflate | composer | yes (image) | yes (image, drawing, mesh) |
| pptx | `s.stdio.pptx` / ecma-376 / *, strict, transitional, base | pptx | DEP zip | composer | yes (presentation) | yes (presentation) |
| step | `s.stdio.step` / ap214 / *, cc1 to cc6 | step | DEP txt | composer | yes (cad, brep) | yes (cad, brep) |
| stl | `s.stdio.stl` / ascii / * | stl | DEP txt, DEP binary | composer | yes (mesh) | yes (mesh) |
| svg | `s.stdio.svg` / 1.1 / *, basic, tiny | svg | DEP xml | composer | yes (drawing) | yes (drawing) |
| tiff | `s.stdio.tiff` / 6.0 / *, baseline | tiff | DEP binary | composer | yes (image) | yes (image) |
| tsv | `s.stdio.tsv` / iana / * | tsv (own dialect only) | none | composer | no | no |
| txt | `s.stdio.txt` / utf-8 / * | txt | DEP binary | composer | yes (document) | yes (document) |
| wav | `s.stdio.wav` / riff-pcm / * | wav (own dialect only) | none | composer | yes (audio) | yes (audio) |
| xlsx | `s.stdio.xlsx` / ecma-376 / *, base, strict, transitional | xlsx | DEP zip | composer | no | no |
| xml | `s.stdio.xml` / 1.0 / *, valid | xml | DEP txt | composer | yes (value) | yes (value) |
| zip | `s.stdio.zip` / 2.0 / *, iso21320 | zip | DEP binary, DEP deflate | composer | no | no |

IFC block (`🏗️ifc`):

| Edge | Dialects | Registry | Note |
|---|---|---|---|
| IFC4X3 ↔ glTF 2.0 | `s.stdio.gltf` / 2.0 | io-mechanism (`IfcIntoGltfNative`, `GltfIntoIfcNative`, `native_exchange.rs:129,139`) and composer (`IfcToGltf`, `GltfToIfc`, `native_exchange.rs:59,76`) | dual registration |
| IFC4X3 ↔ GLB | `framework.io.binary` (CARRIER_BINARY) | io-mechanism (`IfcIntoGlb`, `GlbIntoIfcNative`, `native_exchange.rs:154,164`) | only place `framework.io.binary` is an edge |
| IFC4X3 ↔ STEP text | `s.stdio.txt` / utf-8 (`TXT_DIALECT`) | io-mechanism (`Ifc4x3IntoTxtNative`, `TxtIntoIfc4x3Native`, `step-native.rs:9`, `native-step-import.rs:13`) and composer (`Ifc4x3Composer`, `step.rs:488`; `Ifc4x3FromTxt`/`ToTxt`, `step.rs:526,538`) | `framework.io.text` is not used; text edge goes to `s.stdio.txt` |
| IFC4X3 ↔ BIM | `s.bim.model` / 1 | composer only (`IfcToBim`, `BimToIfc`, `native_domains.rs:42,52`) | `IfcIntoBim`/`BimIntoIfc` (`native_domains.rs:135`) defined but no registration caller found; unconfirmed whether composer `native_domains::entries()` is reached from `io::entries()` |
| IFC4X3 ↔ FEM | `s.fem.fem3d` / 1 | as BIM | `fem::io_entries()` (`🏗️fem/🦀️.rs:46`) includes domains but no registration caller found: neither registry |
| IFC2x3 / IFC4 | `s.stdio.txt` DEP | composer only | no io-mechanism edges |

Per-format detail where the code is partial:

| Format | Status (code) |
|---|---|
| dwg | `ac1018` and `ac1024` both have composers; encoder not traced (unconfirmed) |
| epw | composer present; analyzer completeness unconfirmed |
| mp3, mp4 | byte encode/decode fns exist (`encode_mp3` `🎵️mp3/…/🚪️io/🦀️.rs:214`; mp4 H.264 rejects pic_order_cnt_type 1, interlaced SPS, fragmented MP4: `🎥️mp4/…/🚪️io/🎥️h264/🦀️.rs:136,174,184`, `box-parsing-and-decode/🦀️.rs:503`) but no registered X → bytes edge |
| png, jpg, tiff, bmp, gif, wav, avi | encoders reachable only through hub serializers or remodel plugin, not via registered stdio edges |
| idml | `🚪️io/🦀️.rs` defines a snapshot codec only; no composer row, no IoEntry |
| gltf | definition JSON marks 6 of 7 codecs `unimplemented`, while the composer `gltf` row is live (metadata drift, unconfirmed which is authoritative) |

## 4. Coverage by hub subsets

| Direction | Formats with no hub subset |
|---|---|
| read (no hub deserializer) | binary (carrier by design), deflate, epw, html, idf, idml, inventory, tsv, xlsx, zip |
| write (no hub serializer) | binary, deflate, epw, html, idf, idml, inventory, tsv, xlsx, zip |

Every other in-scope format has at least one hub deserializer and serializer. Deflate and zip are containers consumed by other formats' composers; binary is the carrier. `html`, `tsv`, `xlsx`, `epw`, `idml` have no hub path in either direction.

## 5. Stubs and dead leaves

| Item | Finding |
|---|---|
| idf | Definition only: `definition_only_assembly` (`⚡️idf/🦀️.rs`). No codec, no composer, no IoEntry. Every route to or from idf fails with "no io route". |
| inventory | No Rust io at all, only TS package files. No edges. |
| idml | Snapshot codec only; no composer or IoEntry registration. |
| html, tsv, epw, avi, mp3, mp4, wav | Composer `reads` lists only their own dialect. Not an error, but the registry has no carrier edge into them, so they are reachable only if the caller already holds the format bytes as that dialect. |
| BIM and FEM IfcIntoBim / IfcIntoFem / BimIntoIfc / FemIntoIfc | Defined but not registered in io-mechanism (no call site). |
| Hub serializers writing binary/deflate/zip containers | None exist; the containers are read-only in the registry. |
| Definition JSON status fields | `profiles`, `source_dialects` and many `codecs` are `unimplemented` for formats with live composers (csv, xml, md, docx, …). Metadata is out of sync with code. |

Always-error leaves: none found that return a constant error. The `Err(...)` sites found are guards (wrong dialect, unsupported container feature), not stubs.

## Unconfirmed

- Whether `native_domains::entries()` (BIM/FEM composers) is reached from the IFC 4x3 composer aggregation (`semio_s_artifact_stdio_ifc_4x3::io::entries()`).
- Whether any out-of-repo caller registers the BIM/FEM IoEntry rows.
- Analyzer completeness for epw, dwg ac1018, and idml.
- Which of the `definition` JSON status values is authoritative (code or metadata).

Scope note: no source edited; no builds or git commands run. Scratch listings used during the audit were deleted.
