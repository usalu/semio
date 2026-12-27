# 🔤️ Fonts: phase B edit list

Phase B starts only after "tree compiles" **and** the joint check that mounts the byte-file reference. Guides land before fonts. `S` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`, `ST` = `…/🪆️subsets/🧱️structure`, `E` = `S/✏️editor`, `F` = `🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font`, `H` = `…/🖍️drawing/🔨️modules/🏠️host/🧰️owned`.

## Round of 2026-12-24

**Failures first:** no Rust compiled. The retained inverse and decision of `replaceTextFont` are written by mirroring `replaceTextPath` and need the retained-authority laws.

- `explicit-mutation-arms` had two wrong edits: it replaced `_=>None` of two `match self.phase` with event names, which cannot compile. Removed (40 edits).
- History law `🔤️replace-text-font/🧪️tests/🕰️history`: do, undo, redo, another author's edit of the same text; TypeScript green, Rust mounted by `fonts-phase-b`.
- `🧱️byte-reference` test 6 (`fixture.urls`): the test file (23 Dec 22:01) is newer than its fixture (15:26) and neither was ever committed. The peer's fixture half has not arrived; nothing changed.
- Scripts: `split-crates` still needed, repaired; `list-operations` still needed, was only stopped by the split; `multi-user-wide` partly superseded, reduced. Earlier copies in `🗃️done-lists/`.

## Shipped roots and explicit mutation arms (2026-12-23)

**Failures first:** `list-operations` no longer applies after `explicit-mutation-arms`: it anchors on three catch-alls the list replaces (twice in `🔀️rebase/🦀️.rs`: `_=>PublicationStep::Keep(index)` and the `own` filter; once the `matches!` list in `🪜️candidate-step`). Its owner has to anchor on the explicit arms and add its events to them; until then the checker stops that script and does not check it. Nothing compiled.

- `explicit-mutation-arms` (42 edits, first in the checker): every catch-all over `DrawingMutation` that decides what an event does now names its variants (rebase, image rebase, created layers, candidate owner, digest, candidate steps, retained inverse and decision, and the admission `matches!`). Behaviour is unchanged.
- Catch-alls kept on purpose: projection helpers that are only called after the variant is known (`unreachable!`); previews that show only one kind of event (canvas scope preview, two grab previews, the drag projection); single-variant predicates and `if let`; phase numbers in the retained driver; tests.
- `fonts-phase-b` now adds its events to those arms. `replaceTextFont` is left out of the retained inverse and decision, so the compiler reports the missing handling. It also needed the value preparation step, which the explicit list showed; added.
- The guides batch (`view-features`) adds events without arms: the compiler will report them to its owner.
- `shipped-roots` (module `👷️worker/🫧️shipped-roots`, test green under Node with `@noble/hashes`): a demand for a root in the table is answered from the app's file, pinned in the one blob store. `demandBlobForRendererV1` keeps its signature. Only documents with a hub scope demand blobs today.

## Asset step `fonts-phase-b` (2026-12-23)

**Failures first:** no Rust is compiled. `replaceTextFont` has no retained inverse and decision, so it cannot be published yet; import and remove follow the image asset events. Oracle rows and law tests for the three events are not written. The list stays `complete: false`; its `open` holds the full list.

135 edits: schema (Rust, TypeScript, JSON, proto, GraphQL), diff and apply, mutation enum and unions, text grammars, SQLite (SQL, Rust, TypeScript), host store (footprint, bounds census, clone, candidate steps, retirement, digest), Cargo. It checks after `blob-reference-type` and `view-features`; `check-all-plans.py` exit 0. Run under Node on the tree as it will be then: a snapshot, diff and patch with a font parse, and a font survives the SQLite round trip.

## Imported fonts from end to end (2026-12-23)

**Failures first:** there is still nothing a user can click. Only step 0 is new. Steps 2, 4 and 5 should not be written without a compiler.

| Step | Content | Visible result | State |
| --- | --- | --- | --- |
| 0 | Data path as one test: intake, chunks, the other side rebuilds the file from chunk addresses, font list and search, admission, outlines compared with opentype.js | none (proof only) | done, `🗂️fonts/🧪️tests/🧭️journey`, green without any list; the transfer is a map there, not the blob path |
| 1 | Asset in the drawing: `fonts-phase-b` | none | incomplete: mutation registries after the guides rows, `font: None` literals, Cargo, sqlite. Writable without a compiler, but exhaustive matches are only found by one |
| 2 | Import command: pick, checks and notice, stage chunks, then `importFontAsset` | font is in the file | **needs a compiler**: staged job with blob-write effects, receipts, proof catalogs and command rows; the picture importer it mirrors is about 1,200 lines and its staging by reference is itself prepared and uncompiled |
| 3 | Inspector list with search, weight, italic; `replaceTextFont` | a text can name the font | small once 1 and 2 exist (`font_entries`, `resolve_text_font` are written) |
| 4 | Drawing the text: load chunks, admit, lay out with `FontBytes` | the text is shown in the font | **needs a compiler**: the scene job must wait for `blob-load` and draw a stand-in meanwhile |
| 5 | SVG, PDF, EPS as paths | exports keep the look | after 4: exporters write `<text>` with a family name today; carried-font texts must go through the glyph-outline job first |
| 6 | Second participant | they see it | no code of our own beyond `Mutation::references` (written); needs `blob-reference-type`, `blob-hub-checks`, `blob-browser-transfer`; natively `native-blob-transfer`, whose open items (snapshot-only references are not fetched) apply to fonts too |

CJK: the declaration now states a byte file reference (chunk tree root and size), so the host can store and serve the file like any carried font; who puts the app's own file into the hub's store is open with ade985947885aad60.

## Failures first (round of 2026-12-23)

- **Not done:** GPOS 1 (single), 3 (cursive), 5 (mark to ligature), 7 and 8 (contextual positioning), GSUB 8 (reverse chain). No font in the repository uses them and opentype.js can neither write nor read most of them as a reference; they are step 2 of the shaping plan below.
- **Not done:** import command, font list in the inspector, clipboard and saved files. The import mutation declares its byte file through `Mutation::references`; the prepared list `blob-hub-checks` replaces the hub's refusal of byte files, so sync depends on that list landing.
- **Not wired:** the on-demand CJK font has its declaration, states and tests, but no host fetches it, the draw scene does not append it, exports do not wait and the notice texts are only listed. No route for an app to fetch one of its own files from the guest exists that I found.
- **Red until landed:** new test files that are already in the tree (`🧵️shape/🏷️class/🧪️tests/🚩️flags`, `📍️mark/🧪️tests/🪜️stack`, `🪄️substitute/🧪️tests/🔀️alternates`, `🕳️unsupported/🧪️tests`) pass only with the lists applied; a list cannot create files.
- Rust is uncompiled. TypeScript ran under Node with a stand-in for `bun:test`, not under the test runner. `🔤️font/🧪️tests` test 20 fails there before and after the lists ("font authority repository unavailable": the scratch copy is no repository).

### Lists, in order

`fonts-shaper` → `fonts-layout` → `fonts-fallback` → `fonts-cjk` → `fonts-alternates`. The tests that the lists would have turned red are now edited by the same lists (face, shape, font and catalog tests).

- Mark to mark (in `fonts-fallback`): TypeScript and Rust; the expected offsets are computed by hand from Libertinus Serif's GPOS lookup, marked as such in the fixture.
- Alternates: first entry of the set; fixture font written and read by opentype.js.
- On demand (`fonts-cjk`, module `📇️catalog/⏬️on-demand`): order is bundled fallbacks, then `ON_DEMAND_FONTS`; a font is wanted only when a missing character is in its declared coverage (2032 ranges, written from the file by `on-demand-font-coverage.py`); states absent, loading, ready, offline, changed; exports wait while absent or loading; after a failure the box and a notice stay until `retry`. The file is checked by size and BLAKE3.
- Bytes are rehashed on arrival on every path that exists (ade985947885aad60, read not run); a native fetch from the hub is not written yet.

## Shaping by script (plan only)

1. Choose the script per run from the Unicode script property and pass it to the lookup plan instead of the fixed `latn`; logical start and end alignment for right to left.
2. The missing positioning lookups (GPOS 1, 3, 5, 7, 8; GSUB 8), with fixtures from the chosen fonts and HarfBuzz results (rustybuzz is already a test dependency) as the reference.
3. Hebrew: mark order, `ccmp`/`mark`/`mkmk`, compare with HarfBuzz on pointed text.
4. Arabic: joining type per character, `isol`/`init`/`medi`/`fina`, `rlig` for lam-alef, cursive attachment, marks on ligatures.
5. Devanagari: syllable clusters, reph and pre-base vowel reordering, the `nukt…haln` and `pres…psts` feature stages. The largest step.

Fonts for the user to decide on (nothing was downloaded; all SIL Open Font License 1.1, Noto project):

| Script | Font | Source |
| --- | --- | --- |
| Arabic | Noto Naskh Arabic (text) or Noto Sans Arabic (matches sans text) | github.com/notofonts/arabic |
| Hebrew | Noto Sans Hebrew | github.com/notofonts/hebrew |
| Devanagari | Noto Sans Devanagari | github.com/notofonts/devanagari |

Recommendation: the three Noto Sans faces, loaded on demand like the CJK font.

## Failures first

- **Shaper (prepared, not applied):** `🧾️edits/fonts-shaper.json`. Until it lands, Libertinus Serif (offered in the inspector, `E/📌️panels/🔍️properties/🦀️.rs`, `("libertinusSerif",…)`) fails the text job; The stop-gap list that hid the font is removed. Order: `fonts-shaper`, then `fonts-layout`; neither changes persisted bytes.
- Missing characters no longer refuse a text once `fonts-fallback` is applied; the face tests that expect the refusal then need changing.
- Correction: pair kerning already skips marks (the run keeps the glyph before a mark); the other kern flags are still unread.
- **The compiled-in Libertinus Serif cannot be laid out by the TypeScript engine** (every string, even `a`: "Font filtered layout authority requires resolution"). By reading, Rust has the same rule. The shaper accepts lookup flags 0 and 8 only; the font's default features use 1 (GSUB) and 16 (mark filtering set). Any user font with such lookups is refused the same way. Not fixed.
- Layout from carried bytes (below) admits and lays out, but no text can name a carried font before the persisted fields land.
- Nothing here is applied. The new text below is written against the files as they stand on 2026-12-22 and was not compiled.
- Order agreed with `ac8e761b51ea9258b`: guides land first (`📏️guides-plan.md`), fonts rebase on top. Every "after `assets`" below means after `assets` as guides leave the file.
- **The byte-file reference exists on disk only** (`📡️replication/🎮️mutation/{🗃️byte-reference,🫧️blob-reference}`, Rust and TypeScript): unmounted, uncompiled, `Mutation::references` not yet changed (`T/🧾️edits/blob-reference-type.json`). Do not mount it from here; `📦️content` is not used.
- No image or blob can reach a peer yet, and references are taken from forward operations only, so content present only in a snapshot is named by no envelope (`🖼️large-content.md`, failures 1 and 5). Both apply to fonts.
- There is no subsetting.

## Phase A (done, no schema edits)

`F/🪪️identity` (identity of a file) and `F/🗂️library` (`admit_font`, `font_refusal`, `font_families`, `choose_face`, `preview_line`), each with TypeScript twin, fixture and tests. Nothing calls them.

## Prepared (2026-12-23), failures first

- **Phase B is only partly written.** Not written: layout from carried bytes (the catalog admits compiled-in bytes only, so a carried font cannot be drawn yet), the import command, the inspector list and notice, clipboard, saved-file bundle and exports.
- Nothing is compiled or run. `🧾️edits/fonts-phase-b.json` holds 8 edits (mounts, diff builder, text literals) and is marked incomplete.
- New, unmounted: `S/🧬️schema/📝️text/🗂️fonts/` (asset, text reference, searchable list, stand-in that names the missing font, stepped intake with cancel; Rust, TypeScript, fixture, tests) and the mutation folders `import-font-asset`, `remove-font-asset`, `replace-text-font`.

## Persisted fields, for the schema order after batch 0b

| Where | Field | Form |
|---|---|---|
| new type `DrawingFontAsset` | `family`, `style` | text, 1…512 bytes |
| | `weight` | unsigned 16, 1…1000 |
| | `italic` | boolean |
| | `root` | text, 64 lower-case hex |
| | `byteSize` | unsigned 64, 1…33554432 |
| `DrawingSnapshot` | `fonts` | map id → `DrawingFontAsset`, appended last (after `guides` once they exist), omitted when empty |
| new type `DrawingTextFont` | `family` | text, 1…512 bytes |
| | `weight` | unsigned 16, 1…1000 |
| `DrawingTextBody` | `font` | `DrawingTextFont`, appended after `path`, omitted when absent |
| `DrawingDiff` | `fonts` | `DrawingFontsDelta{entries: map id → DrawingFontAsset or null}` |
| `DrawingLayerPatch` | `textFont` | `DrawingTextFontPatch{value?: DrawingTextFont}` |

Events: `importFontAsset{assetId, asset}`, `removeFontAsset{assetId}`, `replaceTextFont{layerId, font?}`. Binary tags are assigned at landing, in landing order; the 33 to 35 in the three `🔣️.json` manifests are placeholders.

`fontFamily` is unchanged and stays the bundled face that stands in while `font` cannot be shown, so nothing is replaced silently and recorded bytes of today's texts do not move. Italic stays in `typography`. This replaces the earlier idea of turning the enum into a string.

## Formats, limits, licences

- TTF and OTF only. TTC is not read by the parser. WOFF2 files exist in the repo for the web build, but there is no decoder, so WOFF2 is not accepted.
- 32 MiB per file, 64 faces and 64 MiB per document, 128 tables, 4096 name records, glyph count 1…65535.
- `fsType`: installable and editable are accepted; preview-and-print, restricted and bitmap-only are refused, each with an EN/DE sentence (`🗂️library`).

## Bold faces not in the repository (nothing downloaded)

| File | Licence | Source |
|---|---|---|
| `LibertinusSerif-Bold.otf`, `LibertinusSerif-BoldItalic.otf` (optionally `-Semibold`, `-SemiboldItalic`) | SIL OFL 1.1 | the Libertinus releases, `github.com/alerque/libertinus` |

Anta, Kelly Slab and Share Tech Mono are published in one weight (OFL 1.1). Noto Emoji bold is already in the repo.

## Text features next in line (plan only)

1. **Text in a shape.** `DrawingTextBody.area?: {layerId, inset}`, appended. The paragraph engine already takes regions one line box at a time (`supplyRegion`): the job scans the shape's outline at each line's top and bottom and supplies the widest inside span. Overflow is kept and marked. Excludes `path`. Size: schema, job, both hosts, SVG (`tspan` per line).
2. **OpenType features.** `DrawingTextTypography.features?: {tag, value}[]` (at most 32, sorted by tag). Shaping (`🧵️shape`) applies kerning today; ligatures, `smcp`, `onum`, `tnum` and stylistic sets need GSUB support there first. SVG: `font-feature-settings` on editable text only.
3. **Text on a path with own fonts.** No persisted change: `path` and `font` combine. The work is that `DocumentTextJob`, the draft and `layout_path_text` take stored bytes, which is the same missing step as above.

## Rebase on guides

- `DrawingSnapshot` already has `guides` after `artboard`, and `DrawingDiff` has `guides`. `fonts` still goes after `assets`; add it to the same struct, `Default`, retire, minimal constructor and literal sites, to absorb, apply, inverse and `is_empty`, and add `fonts.is_none()` beside `guides.is_none()` in the retained diff predicates.
- `importFontAsset` and `removeFontAsset` are appended after `DeleteGuide` with `binaryTag` 33 and 34 (guides take 29–32).
- The same lists need the font rows: mutation enum, `KINDS` and use lines; TypeScript union, JSON `oneOf`, graphql, proto; text grammars (`.grammar.semio`, `.g4`, `.ebnf`) for snapshot and mutations; metadata subset mounts, oracles catalog, subsets note.
- Host: candidate-step, mutation-digest, footprint, target owner. As for image assets and guides, nothing in the retained decision or inverse.
- SQLite: guides add `draw_guide` (`TABLES` 39 to 40); `draw_font_asset` makes it 41.

## Layout from carried bytes (prepared 2026-12-23)

- New, unmounted: `F/📇️catalog/🧺️carried/{🦀️.rs,🟦️.ts}` with fixture and tests: `CarriedFontAdmissionJob` (bounds and licence first, then one record per step, carried face plus emoji fallback) and `CarriedFonts` (faces shared by content root, 256 faces and 256 MiB per host, released with the last owner).
- `🧾️edits/fonts-layout.json` (11 edits): mounts it and makes the Rust catalog and draw text jobs use `FontBytes` (compiled-in or carried), so one face type runs through layout, draft, outlines and exports.
- Hand check under Node (`carried-font-hand-check.mjs`): Share Tech Mono as carried bytes gives identical lines, glyphs and segments; seven cases (untouched file accepted; empty, truncated three ways, table beyond the file, self-containing glyph refused) end as expected.
- Next, not written because the text has no font field yet: the draw text jobs taking a `FaceSet` for `DrawingTextBody.font`, then import command, inspector list and notice, exports and text on a path, clipboard, saved files.

## Shaper: lookup flags and unsupported lookups (prepared)

All flags (right to left, ignore base, ligature, mark, mark attachment class, mark filtering set) for GSUB and mark-to-base positioning, TypeScript and Rust. A lookup of an unapplied kind is left out instead of refusing the text; `🧵️shape/🕳️unsupported` names them for the interface.

Checked in TypeScript on a scratch copy under Node: glyph ids of five strings in both Libertinus faces equal `opentype.js` (except a combining-mark string, where `opentype.js` neither composes nor reorders); Anta, Share Tech Mono and Kelly Slab equal it on their strings; 12 flag cases and 2 broken tables give the values computed from the font's GDEF (`🏷️class/🧪️tests/🚩️flags`); Libertinus (CFF) and Share Tech Mono as carried bytes are identical to compiled-in.

Default features across the 84 repository font files use lookup types GSUB 1, 2, 4, 5, 6 (one extension, Noto Sans CJK) and GPOS 2, 4, 6; flags 1 and 8 (16 exists in Libertinus outside those features). Left out after the change: mark-to-mark positioning (Libertinus: stacked accents sit unraised), extension, alternates, reverse chain, and GPOS single, cursive, mark-to-ligature and contextual lookups. Contextual chaining, class-based pair kerning and mark-to-base anchors are applied.

## Missing characters, extension lookups, report (prepared: `fonts-fallback`, after `fonts-shaper` and `fonts-layout`)

- A character no face has becomes the empty box of the text's own font; the content is unchanged. Fallback order for everyone and every export: the family, then Libertinus Serif, then Noto Emoji. All faces share the baseline.
- Extension lookups are applied; one lookup may have 4096 subtables (Noto Sans CJK has more than 128 and was refused whole). A kern lookup that wraps something else is passed over.
- The inspector lists missing characters and unsupported features (EN/DE).
- Under Node: Latin, combining marks, Greek, Cyrillic, Hebrew and emoji set in Anta, Share Tech Mono, Kelly Slab and Libertinus; 中 and Arabic show boxes; Noto Sans CJK `office`, `fi fl`, `中文` give the glyph ids of `opentype.js`.

No bundled font covers: Armenian, Arabic, Devanagari, Bengali, Tamil, Thai, Georgian, Hiragana, Katakana, CJK ideographs, Hangul, box drawing; arrows (36 of 112), mathematical operators (82 of 256) and emoji U+1F300–1F64F (717 of 848) are partial. Noto Sans CJK SC is in the repository for print (16 MB, OFL); adding it to the fallbacks is a decision about download size.

Not done, in order: mark to mark, alternates, single and cursive positioning, mark to ligature, contextual positioning, reverse chain.

## Right to left

Works (checked under Node with Hebrew in Libertinus): bidirectional levels and reordering, mirrored brackets, digits left to right inside Hebrew, one baseline. Caret stops of the draft layout follow a line's direction (by reading).

Missing, plan only:
1. Script selection. Every run is shaped with the `latn` script tables; pick the script per cluster run (`hebr`, `arab`, …) from the Unicode data, so a font's own features and mark anchors apply. Niqqud placement is unverified until then.
2. Arabic joining: `isol`, `init`, `medi`, `fina` chosen from joining types, plus `rlig`; cursive positioning. Needs a bundled Arabic font, none today.
3. Alignment: `start`/`end` should follow the paragraph direction; today they are left and right.
4. Caret movement by visual order and selection rectangles across direction changes, in both hosts.
5. Kerning and tracking between right-to-left pairs, compared with HarfBuzz output recorded as fixtures.

## Step 1: framework font source

| File | Place | New text |
|---|---|---|
| `F/🦀️.rs` | after `StaticFontBytes` | `#[derive(Clone)] pub struct SharedFontBytes(pub std::sync::Arc<[u8]>);` with `AsRef<[u8]>` and `artifact_retire_leaf!` |
| `F/🦀️.rs` | after that | `#[derive(Clone)] pub enum FontBytes{Built(StaticFontBytes),Carried(SharedFontBytes)}` with the same two impls |
| `F/📇️catalog/🦀️.rs` | `FontCatalogAdmissionJob` | admits `FontBytes`; `pub fn carried(faces:Vec<SharedFontBytes>,limits:FontOutlineLimits)->Self` admits the carried faces, then the `Noto Emoji` fallback; `new` wraps its sources in `FontBytes::Built` |
| `F/📇️catalog/🟦️.ts` | `FontCatalogAdmissionJob` | takes the expected source list instead of deriving it from the family name; add `carriedFontSources(family,faces,emoji):FontByteSource[]` |

## Step 2: document model

See *Persisted fields* above; the coordinator enters them. Validation then checks each asset's bounds and that the fonts together stay within 64 MiB.

## Step 3: events

Mirror the image pair in `ST/🧬️schema/🧬️mutations/`:

- `📥️import-font-asset/{🔣️.json,🧬️schema,🦠️mutation/{🦀️.rs,🟦️.ts},🧪️tests}`: `ImportFontAsset{asset_id, asset: DrawingFontAsset}`; verb `add`, entity `font-asset`, record `AddedFontAsset`; labels "Add Font" / "Schrift hinzufügen"; fatal when the id exists or the reference is out of bounds (the bytes are admitted by the command, not by the event); inverse removes it.
- `🗑️remove-font-asset/…`: `RemoveFontAsset{asset_id}`; "Remove Font" / "Schrift entfernen"; inverse re-imports. Texts keep their reference and show the missing-font notice.
- `ST/🦀️.rs`: two `pub mod` lines. `ST/🔮️oracles/🔣️.json`: two rows.
- `S/🧬️schema/🔺️diff/{🦀️.rs,🟦️.ts,🛰️.proto,🔗️.graphql,🔣️.json}`: `DrawingFontsDelta{entries: map<id, DrawingFontAsset | null>}` and `DrawingDiff.fonts`.
- `S/🧬️schema/🧬️mutations/{🦀️.rs,🟦️.ts}`: variants `ImportFontAsset`, `RemoveFontAsset`.

## Step 4: exhaustive consumers

Rule: wherever `ImportImageAsset`, `RemoveImageAsset` or `assets` is handled, add the font arm beside it.

- `S/🧬️schema/🔺️diff/{🩹️apply-delta,🧳️retained}/🦀️.rs`
- `H/🔏️digest/{🧮️semantic-digest,🧾️mutation-digest}`, `H/{🧩️mutation-candidate,📐️footprint,🏟️arena/📐️bounds-census,🪜️candidate-step}`
- `S/🚪️io/🪶️sqlite/📸️snapshot/{🦀️.rs,🟦️.ts}`: table `draw_font_asset(id, family, style, weight, italic, root, byte_size)`
- `S/🚪️io/📝️text/🧬️mutations/🎛️field-input/🦀️.rs`: `fontFamily` accepts any string
- `E/💾️store-preparation/🦀️.rs`: only the reference counts towards the retained budget

## Step 5: layout in both hosts

| File | Change |
|---|---|
| `S/🧬️schema/🎬️scene/📋️prepare/{🦀️.rs,🎟️owned/🟦️.ts}` | resolve each reference with `choose_face` over bundled plus `fonts`; node content carries the reference, weight, italic and chosen asset id |
| `S/🧬️schema/🎬️scene/🔤️text/{🦀️.rs,🟦️.ts}` | face cache keyed by (reference, weight, italic) instead of six slots; admission through `carried` |
| `S/🧬️schema/🎬️scene/🔤️text/✍️draft/🦀️.rs` | `layout_draft_text` and `layout_path_text` take the resolved bytes |
| `S/🧬️schema/🎬️scene/🔑️keys/🦀️.rs` | a text root depends on the asset it resolves to |
| `…/🖱️canvas-pointer-down/🔤️text-edit/🦀️.rs` and the React overlay | the overlay names the carried family; React registers it with `FontFace` from the document bytes, wgpu takes the admitted face |

## Step 6: interface

| File | Change |
|---|---|
| `E/🎮️commands/📥️import-font/` (new, like `📥️import-image`) | file dialog for `.ttf,.otf`; `admit_font`; refusal shown with `font_refusal`; one `importFontAsset` |
| `E/{🦀️.rs,🛂️manifest,🗣️terminology,🧾️bounded-commands,🔏️proof-catalogs,🌉️args-bridge}` | register `importFont`, `removeFont` |
| `E/📌️panels/🔍️properties/🦀️.rs` | families from `font_families`, each with its `preview_line`; weight and italic only where a face exists; notice from `choose_face` with **Replace Font / Schrift ersetzen** (`patchLayers` `fontFamily`) |

## Step 7: exports and imports

- PDF, PNG, DXF: outlines; nothing beyond step 5.
- SVG write (`🎨️svg/…/🧵️write/{🦀️.rs,🟦️.ts}`): outlines stay; editable text (`<tspan>`, `<textPath>`) adds `@font-face` with a data URL for carried faces.
- SVG import: a `font-family` naming a carried family keeps it; an unknown one stays as written and shows the notice instead of becoming `anta`.

## Step 8: copy and paste between documents

`E/📋️clipboard/{🦀️.rs,🟦️.ts,🧵️job,🛫️encode,🛬️decode}`: the packet carries the font assets its texts resolve to, like images. Paste re-admits each with `admit_font`: an identical face is reused; `font.duplicate` with other bytes keeps the destination's face; other refusals paste the text with its reference and the notice.

## Content and sync (byte-file reference fixed, not mounted)

The asset keeps `{root, byte_size}`. `ImportFontAsset` declares `references() -> vec![BlobReference::Bytes(ByteReference{..})]`; the envelope line entry is `<hex>:<byteSize>b`. Chunks are 65536 bytes (`BYTE_CHUNK_BYTES`), built and read with `ByteTreeJob` / `ByteReference::chunks` (TypeScript: `byteChunks`, `ByteTreeJob`).

- Import command: `admit_font` (our 1…32 MiB bound and the 64 MiB, 64 faces per document), then `blob_limit_refusal(...)` before making the edit (default 64 MiB per file, configuration), showing its notice in EN and DE; feed the file to `ByteTreeJob` with progress and cancel, store the chunks, then emit one `importFontAsset`.
- Layout: absent content is a missing font (`choose_face` fallback and notice) until it arrives.
- Arrived bytes are untrusted: run `admit_font` and compare family, weight and italic with the asset. A mismatch counts as missing.
- SVG, PDF and PNG export wait for the content and refuse when it cannot be had; no silent fallback.

Still to confirm at the joint check, because it was open in the last state I read (`🖼️large-content.md`): transfer to peers, references for content that is only in a snapshot (SVG import, opened file), retention through undo history, arrival events, and copying blobs between spaces on paste.
