# Export colour profile, layer styles, SVG and JSON export, accessibility (2026-12-24)

Copy: `/private/tmp/f1`. Patches against `/private/tmp/l1`, in this folder, in the order to apply them:

| # | Patch | Content | Applies to l1 alone |
|---|---|---|---|
| 1 | `feature-export-profile-on-l1.patch` | export profile, import notices (file, paste, `image:in`), clipboard PNG | |
| 2 | `feature-layer-styles-on-l1.patch` | five layer effects, Layer Style panel | yes |
| 3 | `notices-image-hub-on-l1.patch` | 11 image-hub notices, 4 duplicate rows removed | yes |
| 4 | `feature-svg-json-export-on-l1.patch` | SVG and JSON export (audit I4) | needs 1, 2 |
| 5 | `feature-accessibility-raster-on-l1.patch` | hidden state in the layers panel, import announced (audit U3) | needs 1, 4 |
| 6 | `feature-paint-host-tool-status-on-l1.patch` | `Paint2dHost`: active tool stated and announced | yes |
| 7 | `feature-history-announcement-on-l1.patch` | shell: keyboard undo and redo announced | yes |

Apply with `patch -p1 -E` (or `git apply`); `-E` removes the one deleted file. Dry run on a copy of l1: 1 to 7 in sequence apply without rejects and give the files of `f1` (only other workers' `Cargo.lock` lines differ); 2, 3, 6 and 7 also apply alone.

**Rust is uncompiled.** No cargo, build or playground ran; nothing was seen in a browser or native window. Every Rust edit, including the new Rust tests, is written only. Expected samples and fingerprints come from the TypeScript twins.

`RX` = raster `✳️any` subset, `pixels/` = `🧰️framework/🔨️modules/🔲️pixels/`.

## Part 1: export profile

| Format | How the export states sRGB |
|---|---|
| PNG | `sRGB` (perceptual), `gAMA` 45455, `cHRM` |
| JPEG | own 480-byte sRGB ICC 4.3 profile in `APP2` |
| TIFF | the same profile in tag 34675 |
| WebP | `VP8X` + `ICCP` + `VP8L` |
| BMP | already did (V4 header, `sRGB`), unchanged |
| GIF | nothing: no standard place |

Both export routes are covered: the banded export commands and the raster PNG, JPEG and TIFF serializers in `RX/🚪️io/📤️export`.

Import (file import, paste and `image:in` media input): a notice with the profile name when pixels were converted, and one when 16-bit PNG or TIFF samples were reduced to 8 bits. Codes `raster.import.converted-to-srgb`, `raster.import.reduced-to-8-bit`, English and German. `Effect::Notify` carries only the sentence; the codes live in `ImportNotes`. New refusals `raster.import.colour-cmyk` (CMYK profile or four-channel JPEG) and `raster.import.colour-lab` (Lab profile or Lab TIFF). A CMYK TIFF without profile keeps its existing `raster.import.tiff-cmyk` text.

## Part 2: layer styles

Added inner shadow, outer glow, inner glow, bevel/emboss (inner, outer, emboss; up, down; size, angle, altitude, two colours) and colour overlay: records, validation, edits, schemas, twins, rendering, SQLite columns, text grammar, notices, labels. Mutation, binary codec and toggle commands needed no new code (`change-layer-style` carries the whole style). No new keyboard toggles.

**Order**, stated in `pixels/💄️layer-style/🦀️.rs`: behind the layer, bottom to top: drop shadow, outer glow, outer outline, outer bevel. Atop, clipped to the layer: colour overlay, inner glow, inner shadow, inner bevel, inner outline.

**Reach** for the recomposite patch: `LayerStyle::effect_reach(effect)` and `reach()` (TS `effectReach`, `styleReach`); `padding()` is how far a style paints outside the content.

| Effect | Reach in pixels, Chebyshev |
|---|---|
| colour overlay | 0 |
| outline | ceil(width) + 1; centred ceil(width/2) + 1 |
| inner glow | size |
| inner shadow | blur + ceil(max offset) + 1 |
| bevel | size + 1 |
| outer glow | ceil(outer outline) + 1 + size |
| drop shadow | ceil(outer outline) + 1 + ceil(max offset + 1.5 blur) + 2 |

The new effects use whole numbers only (bytes times 256, three box passes whose radii add up to the size, whole degrees with a Q14 sine table, offsets in 1/256 pixel). The older drop shadow and outline keep their floating-point code and pixels.

**The style rows moved out of the Inspection panel** into a new Details panel "Layer Style" / "Ebenenstil" (`raster.panel.layer-style`), one section per effect. With all effects on there are 37 rows, about 74 nodes; an inspector section admits 32 children and the whole document 128 nodes.

## Second round

**Clipboard and media input.** The copied PNG states sRGB on both encoder paths (`PngEncodeWork::declaring_srgb`, `CompressedClipboardPng`); other users of the PNG encoder keep their bytes. `image:in` tells the same notices as file import.

**Fault notices.** No ticket patch had written the `raster.image.*` notices (`landing-order-2026-12-23.md` gave that to colour; checked l1, l1-split, r6, r7 and the live tree). Patch 3 adds the 11 in English and German. Green also needed one of each duplicate row removed (`raster.merge.clipping-split`, `raster.outline.settings-invalid`, `raster.outline.nothing-to-stroke`, `raster.style.no-silhouette`), so it deletes four lines of the shared table. **If colour adds these too, keep only one.**

**SVG and JSON export.** Commands `exportSvg` and `exportJson`, run by the existing download job in bounded steps with progress and cancel. New module `RX/🚪️io/🖋️document-export` with a TypeScript twin.
- SVG: groups, placement, opacity, all 16 blend modes (CSS has each), shapes as elements with inside and outside strokes, text as `<text>` at the laid-out lines (wrapping included), pixel layers as embedded PNG. Pixels: masks, layer styles, clipping groups, a group holding any of these, and everything up to an unclipped adjustment layer.
- The list of what becomes pixels stands in the inspector's "Export document" section (nothing selected), with the two actions.
- JSON is the snapshot schema's form. **It holds no pixels**: assets are references to child documents. The inspector says so. A file with pixels in JSON would be a second form and was not made.
- Fonts are not embedded; a viewer without them substitutes.
- The writer's own buffers are not charged to the job's memory grants, unlike the image export.
- The editor main crate is at about 248,000 of 262,144 source bytes (measured by following `#[path]` mounts, not by repo).

**Accessibility (U3).** Canvas, navigator and viewer already had role, name, instructions and live regions; errors and notices go through toasts with `aria-live`. Added: active tool as a polite status (patch 6, outside the lines the pen patch touches), "Undo"/"Redo" after a history chord (patch 7, says which command ran, not that something changed), an imported or pasted image announced (so import now always raises one notice), "Hidden" in the layer row's description (it was only dimmed). The Layer Style panel uses only kit controls, so its colours are the theme's; contrast was **not measured**, and no screen reader or browser run was made. Not done: focus on wgpu (pen); undo from the history panel is not announced.

## Test results (TypeScript, `bun test`, one file at a time, after all patches)

| Test | Pass | Skip | Fail |
|---|---:|---:|---:|
| colour; colour notices and profile | 5; 4 | | |
| PNG; JPEG rows | 2; 2 | 2; 1 | |
| TIFF; WebP; BMP; GIF golden | 2; 2; 1; 1 | 1 each | |
| layer style records; render; effects | 27; 14; 15 | | |
| raster export | 17 | 4 | |
| document export (new) | 4 | | |
| change-layer-style; raster SQLite | 11; 10 | | |
| mask schema; clipboard layer style; shortcuts | 17; 2; 2 | | |
| raster fault notices | 7 | | |
| tool status (new); history announcement (new) | 2; 2 | | |

Skips need files written by Rust tests. The fault-notice test is green in `f1`, which has all patches and the other workers' additions; it was not run on l1 plus patch 3 alone. No component test (vitest) of the two TSX wirings and no typecheck ran.

Oracles: libvips reads the golden TIFF and WebP and reports the profile bytes; macOS `sips` reports sRGB for golden TIFF and WebP and for a PNG and JPEG assembled from fixture bytes. Glows and inner shadow agree with libvips box convolutions within 1, bevel light with librsvg within 8. librsvg renders the written SVG with the expected placement, multiply, group opacity and both stroke positions (text not compared: fonts).

## Against r6 (tile switch), to be resolved when r6 is complete

Dry run of all patches on a copy of r6 as it stood at the end of this round (it is still changing):

- Patch 1: `📂️file/🦀️.rs`, `🎞️reserved-import/🦀️.rs`, `📌️paste/🦀️.rs`: r6 removed the storage notice these lines wrap. Re-add the notice as its own effect, or **import notices are lost**: `self.png.notice_with(None, locale).map(|message| Effect::Notify { message })` (file import: `self.import.png`), and add the message capacity to the reserved bytes.
- Patch 2: the three SQLite snapshot files (table widths changed on both sides; `raster_layer_style` has 31 columns) and `🖥️app/🦀️.rs`.
- Patch 4: the wire-and-action-bridge law test.
- Patches 3, 5, 6, 7 apply. `document-export` reads pixels through `local_owner` and must move to r6's asset door with the other readers.

## Open

1. Compile and run the Rust (all of it is uncompiled), typecheck the TypeScript, browser and native pass.
2. Regenerate the raster component descriptor (`🌎️hub/🧩️compositions/🖨️raster`) for the new panel tab and the two commands.
3. Banded TIFF and WebP files were not checked by a third party (needs Rust output).

## Files changed and created, per patch

### Patch 1

Changed (48):

- `Cargo.lock`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.lock`
- `RX/✏️editor/🎞️reserved-import/📂️file/🦀️.rs`
- `RX/✏️editor/🎞️reserved-import/🦀️.rs`
- `RX/✏️editor/🎞️reserved-import/🪜️base64/🎨️colour/🦀️.rs`
- `RX/✏️editor/🎞️reserved-import/🪜️base64/🦀️.rs`
- `RX/✏️editor/📋️clipboard/📌️paste/🦀️.rs`
- `RX/✏️editor/📋️clipboard/📷️encode/🦀️.rs`
- `RX/✏️editor/📋️clipboard/🗜️compressed/🦀️.rs`
- `RX/✏️editor/📋️clipboard/🦀️.rs`
- `RX/🚪️io/🏭️format-bridges/📦️packages/🦀️rust/Cargo.toml`
- `RX/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs`
- `RX/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📸️jpg/🔖️jfif-1.01/♾️any/🦀️.rs`
- `RX/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🖼️tiff/🔖️6.0/✳️any/🦀️.rs`
- `RX/🧬️schema/📢️fault-notices/🦀️.rs`
- `🌎️hub/Cargo.lock`
- `pixels/🌈️colour/📐️profile/🦀️.rs`
- `pixels/🌈️colour/📦️containers/🦀️.rs`
- `pixels/🌈️colour/🟦️.ts`
- `pixels/🌈️colour/🦀️.rs`
- `pixels/🌈️colour/🧪️tests/🦀️.rs`
- `pixels/🌈️colour/🧪️tests/🧫️fixtures/generate.ts`
- `pixels/🌈️colour/🧪️tests/🧫️fixtures/🔣️.json`
- `pixels/🌈️colour/🧬️schema/🔗️.graphql`
- `pixels/🌈️colour/🧬️schema/🔣️.json`
- `pixels/🌈️colour/🧬️schema/🛰️.proto`
- `pixels/🌈️colour/🧬️schema/🟦️.ts`
- `pixels/📤️export/📦️packages/🦀️rust/Cargo.toml`
- `pixels/📤️export/🦀️.rs`
- `pixels/📤️export/🧪️tests/🟦️.ts`
- `pixels/📷️png/✍️encode/🎟️work/🦀️.rs`
- `pixels/📷️png/✍️encode/🦀️.rs`
- `pixels/📷️png/✍️encode/🧵️rows/🦀️.rs`
- `pixels/📷️png/✍️encode/🧵️rows/🧪️tests/🟦️.ts`
- `pixels/📷️png/✍️encode/🧵️rows/🧪️tests/🦀️.rs`
- `pixels/📷️png/✍️encode/🧵️rows/🧪️tests/🧫️fixtures/🔣️.json`
- `pixels/📸️jpeg/✍️encode/🦀️.rs`
- `pixels/📸️jpeg/✍️encode/🧪️tests/🟦️.ts`
- `pixels/📸️jpeg/✍️encode/🧪️tests/🦀️.rs`
- `pixels/📸️jpeg/✍️encode/🧪️tests/🧫️fixtures/🔣️.json`
- `pixels/🕸️webp/✍️encode/🦀️.rs`
- `pixels/🕸️webp/✍️encode/🧪️tests/🟦️.ts`
- `pixels/🕸️webp/✍️encode/🧪️tests/🦀️.rs`
- `pixels/🕸️webp/✍️encode/🧪️tests/🧫️fixtures/🔣️.json`
- `pixels/🖼️tiff/✍️encode/🦀️.rs`
- `pixels/🖼️tiff/✍️encode/🧪️tests/🟦️.ts`
- `pixels/🖼️tiff/✍️encode/🧪️tests/🦀️.rs`
- `pixels/🖼️tiff/✍️encode/🧪️tests/🧫️fixtures/🔣️.json`

Created (3):

- `pixels/🌈️colour/🏷️srgb/🟦️.ts`
- `pixels/🌈️colour/🏷️srgb/🦀️.rs`
- `pixels/🌈️colour/🗒️notes/🦀️.rs`

### Patch 2

Changed (34):

- `RX/✏️editor/🎮️commands/💄️layer-style/🦀️.rs`
- `RX/✏️editor/📌️panels/🔍️inspection/💄️style/🦀️.rs (deleted)`
- `RX/✏️editor/📌️panels/🔍️inspection/🦀️.rs`
- `RX/✏️editor/📌️panels/🦀️.rs`
- `RX/✏️editor/🔌️app-assembly/🦀️.rs`
- `RX/✏️editor/🖥️app/🦀️.rs`
- `RX/✏️editor/🗣️terminology/🦀️.rs`
- `RX/🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs`
- `RX/🚪️io/📝️text/📸️snapshot/📖️.grammar.semio`
- `RX/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql`
- `RX/🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts`
- `RX/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs`
- `RX/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts`
- `RX/🧪️tests/🧫️fixtures/📢️fault-notices/🔣️.json`
- `RX/🧬️schema/📐️layer-model/🦀️.rs`
- `RX/🧬️schema/📢️fault-notices/🦀️.rs`
- `RX/🧬️schema/🔣️.json`
- `RX/🧬️schema/🧬️mutations/💄️change-layer-style/🟦️.ts`
- `RX/🧬️schema/🧬️mutations/💄️change-layer-style/🦀️.rs`
- `RX/🧬️schema/🧬️mutations/💄️change-layer-style/🧪️tests/🧫️fixtures/🔣️.json`
- `RX/🧬️schema/🧬️mutations/💄️change-layer-style/🧬️schema/🔣️.json`
- `RX/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs`
- `pixels/💄️layer-style/📦️packages/🦀️rust/Cargo.toml`
- `pixels/💄️layer-style/🖼️render/🟦️.ts`
- `pixels/💄️layer-style/🖼️render/🦀️.rs`
- `pixels/💄️layer-style/🖼️render/🧪️tests/🦀️.rs`
- `pixels/💄️layer-style/🟦️.ts`
- `pixels/💄️layer-style/🦀️.rs`
- `pixels/💄️layer-style/🧪️tests/🟦️.ts`
- `pixels/💄️layer-style/🧪️tests/🦀️.rs`
- `pixels/💄️layer-style/🧪️tests/🧫️fixtures/🔣️.json`
- `pixels/💄️layer-style/🧬️schema/🔗️.graphql`
- `pixels/💄️layer-style/🧬️schema/🔣️.json`
- `pixels/💄️layer-style/🧬️schema/🛰️.proto`

Created (6):

- `RX/✏️editor/📌️panels/💄️style/🦀️.rs`
- `RX/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/layer-style.json`
- `pixels/💄️layer-style/🖼️render/💫️effects/🟦️.ts`
- `pixels/💄️layer-style/🖼️render/💫️effects/🦀️.rs`
- `pixels/💄️layer-style/🖼️render/🧪️tests/💫️effects.test.ts`
- `pixels/💄️layer-style/🖼️render/🧪️tests/🧫️fixtures/effects.json`

### Patch 3

Changed (1):

- `RX/🧬️schema/📢️fault-notices/🦀️.rs`

Created (0):


### Patch 4

Changed (21):

- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.lock`
- `RX/✏️editor/🎮️commands/📤️export-formats/🦀️.rs`
- `RX/✏️editor/🎮️commands/🦀️.rs`
- `RX/✏️editor/🎮️commands/🪜️commands-2/🦀️.rs`
- `RX/✏️editor/📌️panels/📦️packages/🦀️rust/Cargo.toml`
- `RX/✏️editor/📌️panels/🔍️inspection/🦀️.rs`
- `RX/✏️editor/📤️export/🦀️.rs`
- `RX/✏️editor/📤️export/🧪️tests/🧫️fixtures/🔣️.json`
- `RX/✏️editor/📤️export/🧬️schema/🔣️.json`
- `RX/✏️editor/📤️export/🧵️work/🦀️.rs`
- `RX/✏️editor/🔁️action-bridge/🦀️.rs`
- `RX/✏️editor/🖥️app/🦀️.rs`
- `RX/✏️editor/🗣️terminology/🦀️.rs`
- `RX/✏️editor/🧪️tests/🔬️unit/🔁️wire-and-action-bridge-laws/🦀️.rs`
- `RX/🖼️content-render/🦀️.rs`
- `RX/🚪️io/📦️packages/🦀️rust/Cargo.toml`
- `RX/🚪️io/🦀️.rs`
- `RX/🧪️tests/🧫️fixtures/📢️fault-notices/🔣️.json`
- `✏️s/🔌️plugins/🖨️raster/🧪️tests/🧫️fixtures/🔏️publication-authority/🔣️.json`
- `🌎️hub/Cargo.lock`
- `pixels/📤️export/🦀️.rs`

Created (6):

- `RX/✏️editor/📌️panels/🔍️inspection/📤️export/🦀️.rs`
- `RX/🚪️io/🖋️document-export/🟦️.ts`
- `RX/🚪️io/🖋️document-export/🦀️.rs`
- `RX/🚪️io/🖋️document-export/🧪️tests/🟦️.ts`
- `RX/🚪️io/🖋️document-export/🧪️tests/🦀️.rs`
- `RX/🚪️io/🖋️document-export/🧪️tests/🧫️fixtures/🔣️.json`

### Patch 5

Changed (3):

- `RX/✏️editor/🎞️reserved-import/🪜️base64/🎨️colour/🦀️.rs`
- `RX/✏️editor/📌️panels/🗿️artifact/🦀️.rs`
- `RX/✏️editor/🗣️terminology/🦀️.rs`

Created (0):


### Patch 6

Changed (1):

- `elements/🖌️Paint2dHost/🟦️.tsx`

Created (4):

- `elements/🖌️Paint2dHost/🔊️tool-status/🟦️.ts`
- `elements/🖌️Paint2dHost/🔊️tool-status/🟦️.tsx`
- `elements/🖌️Paint2dHost/🔊️tool-status/🧪️tests/🟦️.ts`
- `elements/🖌️Paint2dHost/🔊️tool-status/🧫️fixtures/🔣️.json`

### Patch 7

Changed (1):

- `elements/🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx`

Created (3):

- `elements/🏛️ShellHost/📢️history-announcement/🟦️.ts`
- `elements/🏛️ShellHost/📢️history-announcement/🧪️tests/🟦️.ts`
- `elements/🏛️ShellHost/📢️history-announcement/🧫️fixtures/🔣️.json`
