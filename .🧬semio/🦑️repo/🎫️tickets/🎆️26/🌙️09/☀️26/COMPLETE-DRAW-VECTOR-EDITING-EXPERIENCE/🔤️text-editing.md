# 🔤️ Text in the draw plugin

`S` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `S/✏️editor`.

## Failures first

- **The Libertinus fix is prepared, not applied** (`🧾️edits/fonts-shaper.json`); `fonts-serif-safe.json` is the stop-gap. A grapheme no face covers refuses the whole text until `fonts-fallback.json` is applied too.
- **Libertinus Serif does not lay out** in the TypeScript engine (and, by reading, in Rust): the shaper refuses its lookup flags. Added in round 1 and never verified by a layout test in TypeScript.
- **Fonts phase B is only partly prepared** (2026-12-23): a carried font still cannot be drawn, imported or chosen. See `🔤️fonts-plan.md`, *Prepared*.
- **User fonts and bold are not usable.** Identity, admission, families, stand-ins and previews exist as framework modules that nothing calls. The persisted change is planned in `🔤️fonts-plan.md` and waits for a green compile.
- **The start-offset handle still samples the whole path on every canvas render** of a single selected text on a path (idle); only the press is stepped (2048 vertices). The press also walks the document once.
- **No Rust file of this package was compiled or tested.** The coordinator's central run passed the TypeScript typography, kinds-catalog, glyph-outline, region-job and edit-selection tests of earlier rounds; everything added or changed since is written, not run.
- **Fixed, previously wrong:** the baseline of a text is `y + size`. The blank-text caret and the glyph-outline ink box (`y` was 10, is 110) assumed `y`; the old TypeScript oracle repeated the same assumption.
- **Corrected claim:** the production paste anchor already used the prepared vectors. The estimate was only in a dead `paste`/`plan_paste`, now removed.
- **Estimate still used** where no glyphs are read: `drawing_layer_bounds_with_parent` without a text map (callers outside arrange, artboard and export).
- Text on a path: one line (hard breaks become spaces, box width ignored); glyphs whose midpoint leaves the path are dropped; closed paths do not wrap; a deleted, non-path or over-4096-segment target lays the text straight. A percentage `startOffset` imports as 0 and is reported.
- SVG export of a path text writes `<textPath>` even without typography (editable text, needs the font); other plain texts stay outlines.

## What a user can do (once it compiles)

- Set font (incl. Libertinus Serif), italic, alignment, box width, line height and letter spacing in the inspector (EN/DE).
- **Attach Text to Path / Text an Pfad binden** and **Detach Text from Path / Text vom Pfad lösen** (`editSelection` operations `attachTextToPath`, `detachTextFromPath`; inspector rows and context menu). Inspector fields **Start Offset / Startversatz** and **Side of Path / Pfadseite**. No shortcut.
- Export SVG with `<textPath>` and import it (the baseline arrives as an unpainted path layer).
- Align, distribute, flip, rotate, fit artboard, set artboard size, viewer, canvas, properties and export of a drawing without an artboard use glyph bounds.
- Create Outlines, also of a text on a path. A blank text keeps a caret box from the font's ascender and descender and stays selectable.
- The on-canvas editor names no font for authored text, so family and italic reach it through the scene glyphs (checked by reading only).

## Closed lists and contracts to check at the first compile

`editSelection`, `fitArtboardToDrawing` and now `setArtboardSize` run in the resumable region factory.

- `E/🧾️bounded-commands`: `DRAWING_BOUNDED_TOOL_IDS` and contracts (removed), `DRAWING_REGION_TOOL_IDS` and `DRAWING_REGION_PUBLICATION_CONTRACTS` (added, Artifact lane only).
- `E/🔏️proof-catalogs`: same move.
- `E/🖥️play-app`: routes region ids to `region_job::build`.
- `E/🧪️tests/🔬️unit/⌨️command-laws`: union of all id lists; bounded contracts length equals bounded ids length.
- App harness dispatching `EditSelection`, which now settles over several turns: `🧪️tests/🔬️unit-2/🔷️node-laws` (align, ungroup), `🧪️tests/🔬️unit/🧰️utility-laws` (`toPath` undo/redo; manifest options and shortcuts).
- `E/🧪️tests/🌉️args-bridge`, `E/🧪️tests/🔬️unit/🧬️prelude`, `E/🪆️child/🧪️tests`, `E/📌️panels/🗂️layers/🧪️tests` name the lists or ids.
- New operation ids: `E/🎮️commands/🎛️edit-selection/🧬️schema` enum, manifest options, terminology. Manifest also gained `textItalic`.
- `DocumentSceneContent::{Text,Glyphs}` gained `path: Option<SceneTextPath>`; constructors in tests were updated, patterns elsewhere use `..`.

## Removed

`canvas_layer_records`, `DrawingCanvasLayerRecord`, the `📷️framing` module (Rust, TypeScript, fixture, test entry), `resolve_drawing_document_artboard`, `clipboard::paste`.

## Tests to run

- `S/🧬️schema/📝️text/🧵️path/🧪️tests/🔬️unit/{🟦️.ts,🦀️.rs}` (three.js oracle)
- `S/🧬️schema/🎬️scene/🔤️text/🧪️tests/{typography.test.ts,🦀️.rs}`
- `S/🧬️schema/📝️text/📐️typography/🧪️tests/🟦️.ts`
- `S/🧬️schema/🎬️scene/🧵️mounted/📐artboard-work/🦀️.rs`
- `E/🎮️commands/🎛️edit-selection/🔤️glyph-outline/🧪️tests/🔬️unit/🟦️.ts`
- `E/🎮️commands/🎛️edit-selection/🧵️region-job/🧪️tests/🔬️unit/{🦀️.rs,🟦️.ts}`
- `E/🎮️commands/🎛️edit-selection/🧪️tests/🔬️unit/🟦️.ts`, `E/📌️panels/🔍️properties/🎬️actions/🧪️tests`

## Round 5

- Line breaking (framework paragraph engine, TypeScript and Rust): a word without a break opportunity that is wider than the box now breaks between grapheme clusters (CSS `overflow-wrap: break-word`), and overflow at the end of the text no longer adds an empty line. This also changes the layout plugin's text frames. It was never implemented before; the law in the drawing fixture was the first to demand it.
- Text `y` audit: it is the top of the first line, the baseline is `y + size`. Snapping, alignment and selection bounds use glyph rectangles; the estimate spans downwards from `y`; the canvas field in both hosts treats `y` as the top (confirmed by its owner); SVG `<text>` import and export convert with `size`. No other user needed a change.
- On-canvas editing of a text on a path edits it straight at `x`/`y` (owner of the overlay's decision).

Tests added or changed, all written and not run:

- `S/🧬️schema/🎬️scene/🔤️text/🧪️tests/typography.test.ts` (path layer, SVG round trip)
- `S/🧬️schema/📝️text/🧵️path/🧪️tests/🔬️unit/🟦️.ts` and the fixture's `curves` (three.js)
- `S/🧬️schema/🎬️scene/🔤️text/🧪️tests/🦀️.rs` (same curves)
- `E/📌️panels/🔍️properties/🎬️actions/🧪️tests/🖱️menu` (two rows, Rust and TypeScript)
- `E/🎮️commands/🎛️edit-selection/🧪️tests/🔬️unit/🦀️.rs` (attach, detach)
- `S/🧬️schema/🧮️geometry/🧪️tests/📐️bounds/🦀️.rs` (measured artboard)
- `S/🚪️io/📤️export/📦️owned/🧪️tests/🖼️demo-default/🦀️.rs` (canvas growth)
- `🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/🧵️run/📄️paragraph/🧪️tests/🧵️flow/cases.json` (overlong word)

## Round 6

- Glyph direction on a curve: each sampled vertex keeps the exact curve tangent, interpolated along the arc length; a corner keeps both. 32 samples per curve piece. Tangent tolerance 0.01 (worst case in a Python re-computation of the fixture: 0.0023; position 0.15).
- Start offset is a continuous field (typing and scrubbing is one edit, through the scrub machine) and has a diamond handle on the canvas with the sampled path (`🧮️geometry/🎛️handles/🧵️text-path`, gesture `DrawingGrab::TextPath`).
- Rust `textPath` writer and importer tests share `…/📥️import/…/📄️document/🧪️tests/🧫️fixtures/🧵️text-path`.
- `path.matrix`/`path.segments` of a resolved scene text are written only when the referenced path was found.

## Fonts: what exists

| Topic | State |
|---|---|
| Sources | Compiled-in bytes only (`📇️catalog`, 22 sources): Anta, Kelly Slab, Share Tech Mono, Noto Emoji, Libertinus Serif regular and italic. |
| Formats | Single-face TrueType and CFF SFNT. No WOFF, no TTC. |
| Limits | 64 MiB, 128 tables, 262144 glyphs, 1048576 segments, work ceiling 1e9. |
| Document assets | Images only. `DrawingFontFamily` is a closed enum in every schema. |
| Licences | Libertinus and Noto ship their OFL text in the repo. |

Bold faces to add, from the Libertinus release under OFL 1.1 (not downloaded): `LibertinusSerif-Bold.otf` and `LibertinusSerif-BoldItalic.otf`. Anta, Kelly Slab and Share Tech Mono are single-weight families, so they have no bold to add. Noto Emoji bold is already in the repo.

## Fonts: plan (not built)

1. Identity parser (done, TypeScript and Rust): family, style, weight, italic, outlines, embedding permission, glyph count; refuses oversize, container formats and out-of-range tables with stable codes.
2. Document `fonts[]`: `{id, family, style, weight, italic, embedding, data}` beside `assets`; mutations `importFontAsset` / `removeFontAsset` like the image pair. A `restricted` file is refused at import; `previewAndPrint` is shown as such.
3. A text names `{bundled: name}` or `{asset: id}` plus weight and italic instead of the closed enum. This touches every schema twin, so it is one change with the schema owner.
4. `FontCatalogAdmissionJob` and `AdmittedFont` take shared owned bytes as well as `StaticFontBytes`; the TypeScript `loadBuiltinFontSources` gets a document source.
5. Missing font: the text lays out in the default family, stays unchanged in the document, and the inspector shows a notice with **Replace Font / Schrift ersetzen**.
6. Family list with a sample line per family; weight and style offered only where a face exists.
7. Export: PDF and PNG already draw outlines. SVG keeps outlines, except editable text, which embeds `@font-face` only when the permission allows it.

Open cost: font bytes are replicated to every collaborator; without subsetting a CJK font weighs as much as the whole drawing.

## Design: mixed styles inside one text

**Schema.** `DrawingTextBody.runs?: {start, end, weight?, italic?, size?, fill?, link?}[]`. Offsets count Unicode scalar values, so Rust and TypeScript agree. Runs are sorted, do not overlap, are non-empty and hold only what differs from the body; adjacent equal runs merge. Canonical form, so two equal texts are equal data.

**Mutations.** `spliceText {layerId, start, deleted, inserted}` replaces whole-content `updateText` for typing, and moves run boundaries itself (insertion inherits the run before it). `styleText {layerId, start, end, patch}` sets or clears attributes on a range. Both are intents with an exact inverse (the removed text and runs).

**Layout.** The paragraph engine already takes spans `{start, end, size, tracking, face}`: weight and italic become faces in the admitted list. Each glyph carries its span index; the scene groups glyph outlines by paint, so a coloured word is its own filled group. Line height follows the largest size on a line, which the engine does not do today.

**Editing.** The canvas field reports its selection range; the inspector and Cmd/Ctrl+B and I act on it with `styleText`. Without a selection they change the body and clear that attribute from all runs. The field must render runs (contenteditable in the React host, per-run styles in wgpu).

**SVG.** One `<tspan>` per run inside its line, `<a href>` around a linked run; import maps nested `tspan` styles back to runs. Links: only `http`, `https` and `mailto` are accepted on import.

**Order.** After the first green compile, with the schema owner; weight needs the font plan first.

Tests added in this round (written, not run): the Rust writer and importer tests above, `🧮️geometry/🎛️handles/🧵️text-path/🧪️tests` (Rust and TypeScript), `🔤️font/🪪️identity/🧪️tests` (Rust and TypeScript).

## Round 7 (phase A)

- The letters follow the start-offset handle: the gesture preview carries the dragged reference and the canvas re-places a cached straight layout on the sampled path (`layout_path_text` in `✍️draft`). A Rust test compares it with the resolved scene.
- The press samples the path 2048 vertices per step.
- `🔤️font/🗂️library`: admission (bounds, required tables, glyphs, licence bits, 64 faces and 64 MiB per document; preview-and-print licences are refused because a document is edited), families, CSS weight matching with a notice, preview line. Refusals in English and German.

Tests added, written and not run: `🔤️font/🗂️library/🧪️tests/{🟦️.ts,🦀️.rs}`, and `a_dragged_start_offset_paints_the_glyphs_the_commit_resolves_to` in `S/🧬️schema/🎬️scene/🔤️text/🧪️tests/🦀️.rs`.

## Line-break regression (fixed)

The first long-word rule broke inside `( BB)` (32.4 wide, box 32), where no break is allowed after `(` and its blank. A break inside now happens only when the blank-delimited word itself is wider than the box. The older paragraph expectations are unchanged; `🧵️flow/cases.json` holds this case. Checked by replaying the rule in Python, not by running the tests.

