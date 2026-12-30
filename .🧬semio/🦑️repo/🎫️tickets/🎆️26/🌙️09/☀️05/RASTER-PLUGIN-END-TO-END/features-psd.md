# 🥞️ PSD / PSB support, 2026-12-27

No live source was edited. Work copy: `~/raster-features-psd`.

| File | What |
|---|---|
| `features-psd-codec.patch` | new crate `semio-s-artifact-stdio-psd` under `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd`, plus 3 workspace manifests |
| `features-psd-codec.fixtures.tar.gz` | the 12 binary `.psd`/`.psb` fixtures (`patch` cannot carry them) |
| `features-psd-bridge.patch` | raster bridge in `🚪️io/🏭️format-bridges` (**never compiled, and does not compile without the app patch**); needs the codec patch and candidate 3 |
| `features-psd-app.patch` | paged reading, stepped conversion and writing, app wiring; see below |
| `features-psd-harness/` | standalone build, test run and ImageIO oracle |

## Land

```sh
cd /Users/ueli/Documents/semio && T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END"
patch -p1 -F0 < "$T/features-psd-codec.patch"
tar -xzf "$T/features-psd-codec.fixtures.tar.gz"
patch -p1 -F0 < "$T/features-psd-bridge.patch"   # only on candidate 3
repo dependencies lock                            # no Cargo.lock is in the patches
```

## Supported matrix

| Area | Read | Write |
|---|---|---|
| PSD (≤30 000 px), PSB (≤300 000 px; default limit 30 000, caller raises it) | yes | yes |
| RGB, greyscale, 8 and 16 bit | yes | yes |
| CMYK 8/16 | converted to RGB without a profile, notice | no |
| Indexed 8 | expanded to RGB, transparent index to alpha, notice | no |
| Raw, PackBits, ZIP, ZIP with prediction (layers and merged image) | yes | yes |
| Layers: rect, Unicode name, opacity, visibility, 28 blend modes (unknown keys kept), clipping, nested groups incl. pass-through, masks, `Lr16` | yes | yes |
| Image resources, global and layer blocks not interpreted | kept byte for byte | written back |
| Guides | yes | yes |
| Adjustments `levl blnc hue2 thrs post expA brit`; effects `lfx2` | yes | yes |

Reading is bounded (file, dimension, decoded bytes 512 MiB, layers, blocks, group depth), checks sizes before allocating, and runs as `PsdDecoder::new` / `step(budget)` / `cancel` / `finish`. Encoding takes a progress callback that can cancel. Errors are typed with EN/DE text.

**Refused:** Bitmap, Multichannel, Duotone, Lab; 1 and 32 bit; other versions and compression codes; damaged or truncated data; anything over a limit.

**Limits of the implementation:** the CMYK/indexed conversion and tree assembly run in `finish`, not stepped. `new` copies resources and kept blocks (bounded by the file size). Descriptor effects with several instances (`dropShadowMulti`) are only reported.

## Bridge

`raster_document_from_psd(bytes, limits, keep_going)` and `raster_document_to_psd(snapshot, options, keep_going)`, each returning `RasterPsdLoss` entries (23 codes, EN and DE, `diagnostic()`), plus the reader's notices.

- Maps: the layer tree, names, opacity, visibility, lock, clipping, the 16 blend modes raster has, masks, guides, levels, colour balance, hue/saturation, threshold, posterize, exposure, brightness/contrast (approximate), drop and inner shadow, both glows, colour and gradient overlay, stroke.
- Reported: 16→8 bit, colour profile, metadata, other blend modes, pass-through, curves/vibrance/photo filter/mixer/gradient map/selective colour/black and white/LUT/invert, adjustment masks, colorize, extra levels channels, unsupported effects, text, smart objects, vector masks, fill layers, fill opacity, Blend If, mask density/feather. On export: baked transforms, rasterized text/shapes, noise/vibrance/curves/LUT.
- The merged image written on export is raster's own composite, always PackBits.

The wiring into the app is the third patch, below.

## Proven by running (standalone `rustc`)

The codec ran against the **real** deflate inflater, encoder and checksum sources, with a minimal stand-in for `semio-framework-value` (`features-psd-harness/value_shim.rs`): no linkable build of that crate was available.

- 11/11 tests at this patch (13/13 after the app patch): 8 fixtures from an independent Python writer match their JSON projections; one-byte steps give the same result; every compression round-trips; every truncation is refused; every byte flipped three ways causes no panic; cancel; typed refusals; effects and adjustments self round-trip.
- The lib builds without warnings under `unused`, `rust-2018-idioms`, `unused_qualifications`.
- The 8 JSON projections validate against the schema with `ajv`.
- ImageIO (`sips`) as writer: 8-bit RGB and RGBA merged images read exactly, 16-bit within ±2.
- ImageIO as reader of our output: all 24 raw and PackBits variants (PSD, PSB, 8/16, grey, RGB, RGBA) exact. It cannot read any of the 24 ZIP merged images; Python `zlib` decompresses all 24 to the raw bytes.
- Both patches apply with `-F0` on live and on candidate 3.

**Finding:** ImageIO writes invalid PackBits rows into the layer channels of transparent documents (confirmed by a separate Python unpacker; fixture `imageio-rgba8.psd`). The codec refuses them; `PsdLimits::composite_only` reads the merged image, and the bridge falls back to it with `raster.psd.layers-damaged`.

**Without an independent check:** layer structure, masks and groups have only our own Python writer (no PSD library is installed; fixtures are written byte by byte from knowledge of the public format). Adjustment blocks, `lfx2` effects, guides and lock flags have only self round-trips. Nothing was opened in Photoshop.

## Uncompiled

The whole bridge and its 4 tests (`rustfmt` parses them); the crate under cargo and the repo lints; `📋️project.json`, `📜️script.ts`.

## Shared files

`Cargo.toml`, `✏️s/Cargo.toml`, `✏️s/🔌️plugins/🗄️stdio/Cargo.toml`, raster `Cargo.toml`, format-bridges `🦀️.rs` and `Cargo.toml`.

## Count deltas

+1 crate (with its own workspace), +1 raster workspace dependency, +1 dependency of `raster-io-formats`, +11 codec tests, +4 bridge tests, +12 binary and 8 JSON fixtures, +1 schema. Repo ratchets and catalogues that count crates or tests were not checked.

## Tests to run

```sh
repo cargo --store=shared --configuration=prototype -- test --manifest-path "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/Cargo.toml"
repo cargo --store=shared --configuration=prototype -- check --manifest-path "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml" -p semio-s-artifact-raster-raster-io-formats
repo cargo --store=shared --configuration=prototype -- test  --manifest-path "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml" -p semio-s-artifact-raster-raster-io-formats psd
sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/features-psd-harness/run.sh" /Users/ueli/Documents/semio   # standalone, after landing
```

## App wiring: `features-psd-app.patch` (second round; Rust outside the codec never compiled)

For **candidate 4**, on top of candidate 3. Land the three PSD patches together. The bridge patch alone does not compile (`effect_from_params` returns `RasterEffect` on candidate 3); this patch fixes it.

### Candidate 2 has a broken import (found here, fixed here for candidate 4 only)
`🛠️ShellHelpers/📐️picture-limit/🟦️.ts` imports `🎚️grant` with nine `../`; eight are needed. It is in both the candidate 2 and candidate 3 trees. The bundle of its own test fails to resolve it. **Candidate 2 needs the same one-line fix.**

### What a person gets
- **Import Photoshop (.psd)**, picker and drag and drop, for `.psd` and `.psb` up to **512 MiB**. "Import Image" keeps its 16 MiB and does not take PSD.
- The shell writes the file into the browser blob store in pieces (`fileReferenceAbove`) and releases it after the import (`fileReferenceTransient`). The editor loads one 64 KiB chunk at a time through the blob port and decodes it as it arrives: the file is never whole in memory.
- One layer is converted per turn. Progress and cancel apply throughout; the result is one undo step.
- **Report:** a dialog after the import, "Keep Import" (also Escape) or "Discard Import" (undo). The layers are already in the document when it opens.
- **Memory:** layer and mask pixels are totalled before any sample is decoded and held to the device's picture bound. If they do not fit, or the layers would exceed the document's archive budget, or the layer data is damaged, the **merged image is imported instead** and the dialog says why. It is refused only when the merged image itself does not fit.
- **Export Photoshop (.psd):** compositing in bounded turns, then one layer per turn to convert and one per turn to compress; cancellable. 8 bit only (raster holds 8-bit pixels). PSB above 30 000 px, which the canvas limit never reaches.

### Limits
- The final step of each export (assembling the file) and reading `image resources` are single turns. The merged image is decoded even when layers are used.
- The 512 MiB is the shell's own cap for a picked file; there is no smaller file cap per device, only the pixel bound.
- One blob request is in flight at a time: 512 MiB is about 8 200 round trips. Not measured.
- A tab that dies during an import leaves the stored file pinned.
- The export output is limited by `ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES` like every raster export.

### Open
- **`s.stdio.psd` registration** (dialect, declaration, registry entry, viewer/editor, raster stdio kinds). `📜️artifact-definition.json` is written and deliberately not listed.
- No TypeScript codec.

### The drop port and the dialog
The shell's file drop port already existed on live; the patch only declares `fileDrop` arguments on commands. Live has no dialog report, so `📨️UIDialog` gets a seeded `dialogReport` text. Live does not declare a drop port on `importPngFile`; the patch does, as live's `file-drop` test expects.

### Base
Frozen candidate 3. Live moved under it after the 14:31 sync (notably `📥️document-load-effects`), so rebase that file when candidate 3 is rebased.

### Shared with candidate 3
Editor: `🎞️reserved-import/📂️file`, `🎮️commands/🦀️.rs`, `🔭️view/📇️contracts`, `🔁️action-bridge`, `🔌️app-assembly`, `🖥️app`, editor `Cargo.toml`, the wire laws test; the publication-authority fixture. Shell: `📥️document-load-effects`, `📐️picture-limit` and its test. Outside candidate 3 but framework: `🗂️byte-file-import`, `📨️UIDialog`.

### Count deltas
+3 commands (`importPsd`, `importPsdFile`, `exportPsd`), view command contracts +1, download tools 9→10, export format table 7→8, +1 dialog, +1 tool factory, codec tests 11→13, bridge tests 4→6, TS tests +3, `drop.json` unchanged except the drop port it already listed.

### Proven by running
- Codec 13/13 standalone: every fixture fed in pieces of 1, 7, 61 and 65 536 bytes gives the same document; truncation and byte damage still refused without panics; round trips through the stepped encoder.
- ImageIO reads all raw and PackBits output of the stepped encoder exactly (24 variants); Python `zlib` checks the 24 ZIP ones.
- `node`: picture-limit 11/11, byte-file 3/3 and release 2/2.
- Changed Rust parses (`rustfmt`); the three patches apply with `-F0` on candidate 3.

### Tests to run
```sh
repo cargo --store=shared --configuration=prototype -- test --manifest-path "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/Cargo.toml"
repo cargo --store=shared --configuration=prototype -- test --manifest-path "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml" -p semio-s-artifact-raster-raster-io-formats psd
repo cargo --store=shared --configuration=prototype -- check --manifest-path "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml" -p semio-s-artifact-raster-raster-editor
```
Then the editor tests (`file_drop`, `wire_and_action_bridge_laws`, export) and by hand: a large layered PSD by picker and by drop, cancel midway, one that exceeds the pixel bound, export, reopen in Photoshop.
