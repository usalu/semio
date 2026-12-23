# 🧿 Stdio hub and codec audit (read-only)

Scope: `✏️s/🔌️plugins/🗄️stdio`. Read-only: no build, no test run, no git command. Every claim below cites the file or grep evidence I looked at. Anything not looked at is marked **not checked**. Runtime behaviour is inferred from source, not executed.

Target: `plan.md` in this ticket. A cell is done only with leaf, declaration, reachability, test and faithful reporting.

## A. Hub `🧿️semio/🏅️standards/🔖️v1/🪆️subsets/*`

### A.1 Hub subset status

Import and export entries come from each subset's `🚪️io/📥️import/🦀️.rs` and `🚪️io/📤️export/🦀️.rs` (`entries()`). The aggregate `🧩️composition/🦀️.rs` `ALL` list is the only other place conversions are wired.

| Subset | Import (declared) | Export (declared) | Status |
|---|---|---|---|
| 🔺️mesh | gltf, stl(ascii), obj, ply, las | gltf, stl(ascii), png, obj, ply, las | real, but lossy on export (see B.4). dwg leaves compiled but not declared (see A.3) |
| 📐️cad | dxf r12, dwg ac1024, step ap214 | dxf r12, dwg ac1024, step ap214 | real; step only Line/Circle export |
| 🧊️brep | step ap214 | step ap214 | real; step only |
| 🖊️drawing | svg 1.1, dxf r12 | svg 1.1, dxf r12, png 1.2 | real. pdf 1.7 leaves exist for both directions but are wired only via `ALL` in composition, not in the subset (A.3) |
| 📑️document | docx, md, txt, pdf 1.7 | docx, md, txt, pdf 1.7 | real; txt and md export silently drop formatting (B.4) |
| 📽️presentation | pptx ecma-376 | pptx ecma-376 | real, not checked deeply |
| 🖼️image | png, jpg, gif89a, bmp v3, tiff 6.0 | png, jpg, gif89a, bmp v3, tiff 6.0 | real; gif export refuses >256 colours; bmp export alpha and later frames dropped (doc) |
| 🔊️audio | mp3, wav | mp3, wav | wav real. **mp3 export refuses any real PCM** (`🎵️mp3` export leaf: returns `InvalidValue` when samples are non-empty). mp3 import yields metadata only, no samples (leaf doc) |
| 🔢️value | json, xml, csv | json, xml, csv | real; csv oracle-tested |
| 🌊️flow | json | json | real, lossless per leaf doc |
| 🏛️model | ifc 4, bcf 2.1 | ifc 4, bcf 2.1 | real; IFC export is partial (documented) |
| 🎬️video | mp4, avi | mp4, avi | container-level, payload opaque |
| 🎞️animation | gltf, mp4, gif89a | gltf, mp4, gif89a | mp4 export: one synthetic track, empty samples, only first timeline/channel (documented) |
| ✉️base | none | none | **missing**: no conversions |
| 📊️table | none | none | **missing**: plan wants csv, tsv, xlsx, json. tsv and xlsx codecs exist in stdio but have no hub edge |
| 🔤️text | none | none | **missing**: plan wants txt |
| 🕸️graph | none | none | **missing**: plan wants json, txt, GraphML, csv edge list |
| 📦️object | none | none | **missing** |
| 🧰️kit | none | none | **missing** |
| 🔣️.json | not checked | not checked | folder present, not inspected |

Hub `io` for the six missing subsets contains only `💾️binary`, `📝️text` and `🪶️sqlite` (persistence, not interop).

### A.2 Stdio formats with no hub edge

Checked against all `entry_of::<…>` lines in the hub io and `ALL`.

- No hub edge: **html** (`🌐️html`), **epw** (`🌦️epw`), **zip** (`🎒️zip`), **tsv** (`📑️tsv`), **xlsx** (`📕️xlsx`), **idml** (`📚️idml`), **deflate** (`🗜️deflate`), **idf** (`⚡️idf`), **inventory** (`📇️inventory`), **binary** (`💾️binary`, persistence only).
- **webp: no folder anywhere in stdio.** Only mentions are in a `Cargo.lock` and an unrelated fixture.
- Codec-level status of the no-edge formats:
  - html, epw, zip, deflate, idml: decode/encode functions exist (grep of `pub fn decode*/encode*`).
  - idf: one `🦀️.rs`, no standards dir, no codec (**missing**).
  - inventory: TypeScript package only, no Rust codec (**missing**).

### A.3 Unmounted or undeclared leaves

Checked by reading each io root's `#[path]` mounts and `entries()`, then matching each leaf file.

1. **drawing import pdf 1.7** (`🖊️drawing/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.7`): not mounted in the drawing io root, not in its `entries()`. Reached only through `🧩️composition/🦀️.rs` `ALL` (`semio_s_artifact_stdio_semio_drawing_pdf_import::CONVERSION`). Its own subset therefore does not declare it.
2. **drawing export pdf 1.7**: same situation (composition `ALL` only).
3. **drawing import dwg ac1024** and **drawing export dwg ac1024**: mounted in the io root, but not in `entries()`. Not declared.
4. **mesh import dwg ac1024** and **mesh export dwg ac1024**: compiled behind the default `dwg` feature, mounted, but not in `entries()`. Not declared.
5. **svg export** (`🖊️drawing` export): mounted through an external crate (`semio-s-artifact-stdio-semio-drawing-svg-export`), so my path-mount grep reported it as unmounted. It is declared and wired. Not a gap.
6. Not checked: every codec-level `🗿️artifacts/<format>` root mount tree. Root `Cargo.toml` excludes `🗿️artifacts/**` entirely, so codecs build in their own workspaces that I did not check.

### A.4 Hub tests and oracles

Per hub leaf: `#[test]` and `#[semio_framework_async_macros::async_test]` counted in the leaf's `🧪️tests` folder, plus references to a third-party crate in the same folder.

Hub leaves with **no third-party oracle reference** in their own tests (both directions unless noted): md, txt, docx, pdf (document), pptx, step (brep and cad), dwg (cad, mesh, drawing), ifc and bcf (model), ply (mesh), gltf import (mesh), stl import (mesh, first entry), avi (video), mp4 import (video, one of two), gif (animation, one of two), svg (drawing, 1.1 leaf), mp3 import (audio).

Important: most of these formats have codec-level oracle crates in `🔮️oracles` (for example pdf uses `lopdf`, docx and pptx use `zip` and `quick_xml`, ifc uses `ruststep`). Hub-level absence does not mean the codec is untested. Codec-level oracle status is in section B.

Round-trip tests: present in several leaves (`rt=` counts in the per-leaf run). Not summarised in full.

### A.5 Silent drops in hub export

These exporters return bare bytes with no `Notice` (grep `notice` = 0 in each file, and `serialize` returns `Result<Self::Into, PackError>`):

- `🔺️stl` ascii export: `uvs`, `colors`, `material_id` dropped (module doc).
- `🧊️obj` export: `material_id` and `colors` dropped (module doc).
- `🧱️ply` export: `material_id` dropped (module doc).
- `☁️las` export: normals, uvs, material, connectivity dropped by definition (module doc). Connectivity drop is documented as intentional.
- `🔤️txt` export: all formatting, styles, images, page breaks dropped; no diagnostic.
- `📝️md` export: styles, underline, image bytes dropped; no diagnostic.
- `📜️docx` export: no `Notice` (grep = 0); drop behaviour not checked in detail.
- `🎞️animation` → mp4: first timeline/first channel only; other timelines and channels dropped (module doc). Runtime notice not checked.

Exporters that do report losses through `Notice` or typed refusals: drawing svg/dxf/png/dwg/pdf (loss mentions 100+), image gif/jpg/tiff, mesh png, value csv/xml (typed errors).

Import side, silent loss: hub `🖼️image` tiff import decodes **IFD 0 only** (leaf doc); other pages dropped. Runtime notice not checked.

### A.6 Hub-level blockers for the plan

- `audio→mp3` export cannot run for real audio. No PCM encoder exists in the repo (leaf doc).
- `table`, `text`, `graph`, `object`, `kit`, `base` have no hub conversions at all.
- Hub `document` export to txt and md drops formatting with no notice.
- Exports to stl/obj/ply/las drop material and colour data with no notice.

## B. Format codecs (`🗿️artifacts/<format>`)

### B.0 Method

- Grep for `todo!`, `unimplemented!`, `unreachable!` in non-test, non-oracle code: **zero hits** in the whole stdio tree.
- Grep for refusal literals (`unsupported`, `not supported`, `not implemented`, etc.) in non-test code; read the unique messages per format.
- Grep for public `decode*`, `encode*`, `parse*`, `write*`, `read*`, `serialize*` functions per io folder.
- Third-party oracle crates from each format's `🔮️oracles/📦️packages/🦀️rust/Cargo.toml`, plus usage counts in `🔮️oracles` and `🧪️tests`.

Codec-level tests and oracles were counted, not run. Nothing was executed.

### B.1 Per format

| Format | Decode | Encode | Supported variants (evidence) | Unsupported or gaps (evidence) | Third-party oracle (codec) |
|---|---|---|---|---|---|
| ☁️las | yes | yes | 1.0 header subset; point formats 0–3 named in code | LAS 1.4 extended count refused on encode (production error string). **LAZ: not present** (grep) | `las` crate |
| 🖋️dxf | yes (ASCII) | yes | r12 header subset | binary DXF refused; DWG-looking files refused (`AC10…` first line). **No `$ACADVER` version gate**: AC1015+ ASCII goes through the r12 parser, untested | `dxf` crate |
| 🖊️dwg | yes | yes | ac1024 decode and encode (cad, mesh, drawing). ac1018 has `deserialize`/`serialize` only | AC1027+ not found by grep. Hub uses ac1024 only | **none** (oracle package has no third-party deps) |
| 🔺️stl | yes (ASCII and binary, size-based detection in `decode_stl_auto`) | yes (ascii and binary both exist in the codec) | ASCII and binary decode | hub export uses `encode_stl_ascii` only: **binary STL export not wired** | `stl_io` crate |
| 🧱️ply | yes | yes | ascii and binary_little_endian (test asserts header) | binary_big_endian: no codec hit (only pack and binary persistence) | `ply-rs` crate |
| 🗽️obj | yes | yes | 3.0 geometry | no materials/MTL in the hub path (drop, A.5) | **none** |
| 🧊️gltf | yes (gltf + glb) | yes | glb version 2, data URI base64, accessor types, `KHR_lights_punctual`, `KHR_materials_*` strings | `KHR_draco_mesh_compression` string appears only in tests/oracles; **no `extensionsRequired` gate** in decode. Draco files are not decoded and not refused (not run) | `json` crate |
| 🏗️ifc | 2x3 decode, 4 decode, 4x3 parse | 2x3 encode, 4 encode, 4x3 write | IFC4 in hub; 2x3 codec exists with cobie/cv20/sav subsets, **not wired** | 4x3 native: mapped, swept, boolean, boundary and relational-void evaluation refused (production doc). Complex entity structural validation unsupported | `ruststep`, `semio-s-plugin-stdio-part21-test-oracle` |
| 💬️bcf | yes | yes | 2.1 markup | not checked | `zip`, `quick-xml` |
| 📐️step | yes | yes | AP214 base and cc1–cc6 subsets | unsupported entity and arity refused (production). Hub only line and circle export | `ruststep` |
| 🎥️mp4 | yes (demux, parse SPS dimensions) | yes (muxer) | isobmff; avcC and avcC-extended | fragmented MP4 refused (production). **No video encoder.** vp09 and hvcC sample entries refused | `mp4` crate |
| 📼️avi | yes | yes | hdrl, vids streams | other stream types not in hub | `riff` crate |
| 🎵️mp3 | yes (frames, ID3v1, ID3v2) | yes (`encode_mp3`, re-serialises frames) | MPEG-1 Layer III metadata and frames | **no PCM→MP3 encoder anywhere**; mp3→audio gives no samples; ID3v2.3 encoding refused (string seen, location not checked) | `id3` crate |
| 🔊️wav | yes | yes | riff-pcm; hub writes Float32 always | bit depths other than the hub-written Float32 not checked | `riff` crate |
| 📷️png | yes | yes | 1.2 | interlaced (Adam7) support not verified: `interlace` string appears in the decoder root, not read | `png`, `flate2` |
| 📸️jpg | yes (baseline and progressive decode, `📈️progressive` module) | baseline encode only (`encode_jpg` real baseline encoder) | JFIF 1.01 | encode not progressive. Arithmetic coding not checked. Adobe transform refused for some cases | `image` crate |
| 🖼️tiff | yes (document subset) | yes (document subset, PackBits) | none, PackBits, Fax (Group3/4 enum), 8-bit RGB | **LZW, Deflate, ModifiedHuffman, Group3/4 deliberately fail** (code comment line 300). Baseline subset: uncompressed 8-bit only (refusal strings) | `tiff`, `image`, `png` crates |
| 🎞️gif | yes (87a and 89a) | yes | 87a and 89a | **encode refuses >256 unique opaque colours** (no quantization). Plain-text plus image frame combo refused | `gif` crate |
| 🪟️bmp | yes | yes | BI_RGB bit depths named in refusal | BI_RLE, BI_BITFIELDS not checked. Hub export RGB24 bottom-up only, alpha dropped | `image` crate |
| 📖️pdf | 1.4 and 1.7 decode (base), password decryption | 1.4 and 1.7 encode | Filters: Flate, DCT, LZW, ASCIIHex, ASCII85, RunLength, CCITT, JBIG2 (decoder exists), JPX, Crypt (named). Text extraction exists but "structurally flat" (leaf doc) | PDF/A (`a`), UA, H, E, X, VT subsets: **parse only**, no decode or encode. Flate preset dictionaries refused. Standard security dictionary refused if malformed | `lopdf` crate |
| 📜️docx | yes | yes | ecma-376 base, transitional, strict (decode and encode) | export no notices | `zip`, `quick-xml` |
| 📽️pptx | yes | yes | ecma-376 base, transitional, strict | hub: no notices on export | `zip`, `quick-xml` |
| 📕️xlsx | yes | yes | base, transitional, strict (decode and encode); calculation engine (lookup, statistics, financial, text, database, array) | array and dynamic-metadata formulas refused on load ("unsupported array formulas request recalculation on load"). **Date system (1900 or 1904) not checked** | `calamine`, `quick-xml`, `rust_xlsxwriter` |
| 📊️csv | yes | yes | RFC 4180 with dialect options | not checked beyond hub | `csv` crate |
| 📑️tsv | yes | yes | IANA TSV | no hub edge | `csv` crate |
| 🔣️json (🧾️json) | yes | yes | RFC 8259 base, geojson read and write, i-json | not checked | `json` crate |
| 📰️xml | yes | yes | 1.0 base, valid subset | unsupported DTD forms refused (only typed ENTITY) | `quick-xml` |
| 🔤️txt | yes | yes | utf-8 | BOM and other encodings not checked | `bstr`, `csv` |
| 📝️md | yes | yes | CommonMark | not checked | `comrak` |
| 🎨️svg | yes | yes | 1.1 base, basic, tiny subsets. Filter primitives refused in basic | `🎨 style`, `📐 geometry` modules exist | `quick-xml`, `serde_json` |
| 🌐️html | yes | yes | 5 | only `DOCTYPE` and comments at top level; other `<!` refused | `html5ever`, `markup5ever_rcdom` |
| 🌦️epw | yes | yes | energyplus | no hub edge | `csv` |
| 🎒️zip | yes | yes | 2.0 base, iso21320 | ZIP64 handled (many mentions). Multi-disk refused. Unsupported compression method and extra fields refused. Encryption not checked | `zip` |
| 🗜️deflate | yes | yes | zlib (RFC 1950) | window_bits 0 and 6 refused; preset dictionary refused | `flate2` |
| 💬️bcf (zip container) | yes | yes | 2.1 markup | see zip | `zip`, `quick-xml` |
| 📚️idml | yes (io folder present) | not checked | 8.0 | "unsupported or truncated IDML operation version" | none |
| ⚡️idf | no codec | no codec | | **missing** | none |
| 📇️inventory | TypeScript only | TypeScript only | | **missing** | none |
| webp | — | — | | **absent** | — |
| 💾️binary (raw) | yes | yes | persistence | not interop | none |

### B.2 Oracle coverage summary

- Formats with a third-party oracle crate at codec level: las, html, epw, zip, gif, mp4, svg, mp3, ifc, bcf, csv, step, tsv, xlsx, pdf, docx, md, xml, png, jpg, avi, pptx, wav, txt, stl, dxf, tiff, deflate, gltf (json), ply, json, semio, bmp.
- **No third-party oracle crate**: dwg, obj, idml, idf, inventory, binary (raw). Plus the zero-dependency oracle for each of these.
- Oracle `.rs` files at format level are only mount points. Real oracle tests sit in `standards/subsets/*/🔮️oracles`. Counts are in section B.3.

### B.3 Oracle test counts

Codec-level `🔮️oracles` and `🧪️tests` counts (rs files under those folders, not run):

- pdf: 21 oracle files, 418 test files. xlsx: 18 and 132. ifc: 12 and 113. step: 17 and 99. gltf: 8 and 265. semio: 2 and 698.
- Lowest: wav 2 oracle files, gif 3, md 2, zip 4 (hub-level counts are in A.4).

## C. Ranked codec and hub gaps blocking domain plugins

Ranking criterion: how many domain artifacts or user flows the gap blocks, weighted by how central the format is.

1. **audio → mp3 export refused for any real samples; mp3 import gives no PCM.** No PCM encoder in the repo. Blocks any audio export to mp3 and any mp3 editing.
2. **Hub table, text, graph, object, kit, base have zero conversions.** Blocks every table artifact (program, forms, vcs, curation, sequence) from csv, tsv, xlsx and json, and text and graph artifacts from txt, GraphML, csv.
3. **xlsx and tsv codecs exist but have no hub edge.** Blocks xlsx and tsv for all tabular artifacts. Also blocks norm xlsx report export. xlsx array and dynamic formulas refused on load; date system not checked.
4. **Lossy exporters drop data without a notice**: stl, obj, ply, las (material, colours, uvs, normals), txt and md (all formatting, images), docx (not checked in detail). Breaks plan criterion 5 (faithful).
5. **DWG: only ac1024; no AC1027+; no third-party oracle; DWG leaves unwired (drawing and mesh, both directions) and undeclared.** Blocks dwg in mesh, drawing and cad beyond ac1024, and makes DWG output unverifiable by an independent reader.
6. **IFC: hub uses IFC4 only; 2x3 codec unwired; 4x3 refuses mapped, swept and boolean geometry; IFC export geometry partial.** Blocks ifc import and export of any model using 2x3 files or boolean or swept geometry.
7. **Drawing pdf 1.7 import and export leaves unwired in the subset (composition only).** Blocks pdf in the drawing subset when used outside the full catalog. Also pdf 1.4 has no hub edge at all.
8. **Animation and video mp4 export produce structurally valid but empty tracks (no payload); fragmented MP4 refused on import; no video encoder.** Blocks real mp4 output from animation and video.
9. **glTF Draco (`KHR_draco_mesh_compression`) not decoded and `extensionsRequired` not enforced.** Draco files are likely to fail or produce empty geometry silently (not run). Blocks glb and gltf from many DCC tools.
10. **GIF export refuses >256 colours (no quantization); TIFF import reads IFD 0 only and TIFF LZW, Deflate and CCITT refused; JPEG encode baseline only.** Blocks raster exports of coloured or multi-page sources.

Also noted (below top 10): STL binary export not wired (hub uses ASCII); LAS 1.4 encode refused and LAZ absent; DXF version not gated; webp absent; idf and inventory have no codec; PLY big-endian not found.

## D. Not checked

- No build, no test run, no runtime behaviour. Everything above is from source and grep.
- Codec-level mount trees for each format root and their `📦️packages` workspaces.
- Hub `🔣️.json`, `✉️base`, `📊️table` and `🕸️graph` folder contents beyond io absence.
- Docx export drop behaviour in detail; presentation (pptx) hub details.
- XLSX date system; ZIP encryption; BMP BI_RLE and BI_BITFIELDS; WAV bit depths; PNG interlace; JPEG arithmetic coding; IDML codec details; BCF codec details.
- Whether any `Notice`-less exporter emits a diagnostic at a layer above the leaf.
- Draco and other glTF extensions at runtime.
