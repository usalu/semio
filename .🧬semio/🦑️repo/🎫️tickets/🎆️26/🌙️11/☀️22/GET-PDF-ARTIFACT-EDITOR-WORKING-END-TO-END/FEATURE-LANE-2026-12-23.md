# Feature lane: PDF 1.7 editor (2026-12-23)

`R` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base`, `P` = `R/✏️editor/🖼️page`, `T` = this folder.

## State

Nothing below is verified by a test run yet. One filtered run (`feature-page-append`) is queued at the cargo gate behind the compile lane.

| Item | State | Where |
| --- | --- | --- |
| 1 Appending page operations | In the tree (written just before `BUILD-HOLD`), not compiled | see below |
| 2 PNG export | Patch, not compiled | `FEATURE-PATCHES/1-png-export.patch` |
| 3 Block resize handles | Patch, not compiled. Block copy and paste had already landed (test `a_copied_text_block_pastes_as_one_block`) | `FEATURE-PATCHES/2-block-resize.patch` |
| 4 Custody host grant | Native host patch, not compiled; browser host designed only | `FEATURE-PATCHES/3-custody-host-grant.patch` |
| Robustness finding 8 (press places the whole page) | Patch, not compiled; confirmed by reading | `FEATURE-PATCHES/4-press-hit-test.patch` |
| Gap 9 font file embedding, gap 8 in part | Patch, not compiled | `FEATURE-PATCHES/5-font-file.patch` |
| Gap 7 recovery | Checked by reading; one part open, for the host lane | see below |

The five patches passed `git apply --check` together. Apply with `git apply` once `BUILD-HOLD` is gone.

## 1 Page operations append on Save

- `R/✏️editor/💾️native-save/🗺️page-map.rs` (new) matches typed pages to original leaves. `🧷️increment.rs` gained the stages `Map` and `Arrange`; moved, new and duplicated pages then run through the existing per-page planner.
- A page whose list changed is read twice (once to map, once to plan). Text edits without a page change take the old route.
- Still asks for a rewrite: a tagged file that gains or loses a page; a change that alters the form field graph (deleting or duplicating a page with widgets). The design's "restate only those field dictionaries" is not done.
- Certified files refuse page operations; approval-signed files append.
- Fixture `R/🧪️tests/🧫️fixtures/📄️page-append/🔣️.json`; tests `💾️native-save/🧪️tests/🔬️original-save/📄️page-append.rs`, read back with lopdf. The test crate has three new dev-dependencies.

## 2 PNG export

- Retained work `ExportWork`: stage `export-png`, one bounded slice of pixels per step, cancellable between steps. Text and SVG still settle in one step.
- Glyph outlines: embedded fonts as before; other text takes the bundled Anta, Share Tech Mono or Kelly Slab outlines (three font crates join the paint crate). The shapes differ from the document's named font; widths follow the PDF metrics.
- Linear gradients, dashes, caps, joins and multiply are drawn. The scene carries no other blend mode and no transparency group. Thumbnails keep word bars.
- SVG export now draws those outlines too instead of `<text>`, the likely cause of the failing `every_page_paints_its_ink_inside_its_view_box`.
- Independent checks: ink boxes against the CoreGraphics boxes of the fixture (tolerance 2 px for PNG; the substitute face may need a wider one), layer fidelity against resvg.
- Not checked: that the host shows the stage of a running export.

## 3 Text block resize

- A selected block offers corner and side handles. A side wraps all words again as one paragraph (hard line breaks are not kept). A corner scales the font size.
- On a page rotated by 90 or 270 degrees a side drag scales instead of wrapping.
- The patch changes one assertion in `content_operations` (block overlay layers 1 → 13), a file the compile lane owns.

## 4 Original-file custody grant

Native host (in the patch): the capability `storage.custody` with scope `<plugin id>/<user id>` preopens `<custody root>/<plugin>/<user>` at `/custody` and sets `SEMIO_PLUGIN_CUSTODY_DIRECTORY`. The host resets a directory above 256 MiB; the PDF custody keeps its own bound (16 files, 128 MiB). No WIT or manifest change. An embedding has to call `WasmtimeRuntime::with_custody_root` with a folder under the user's local data root and issue the grant; no embedding does yet.

Browser host (not implemented): the actor's WASI profile (`🔌️plugin/🌐️browser-bundle/🌐️wasi/🟦️.ts`, `browserWasiInterfaces`) has no `wasi:filesystem`, so there is nothing to preopen. Needed:
1. A bounded `wasi:filesystem` types and preopens subset in that profile, one preopen `/custody`, over an in-memory tree.
2. Persistence to OPFS under `custody/<plugin>/<user>`, loaded before instantiation and flushed after a turn (`OpfsFilesystemAdapter` of `preview2-shim` does this; whether to use it or an own adapter is open).
3. The variable through `wasi:cli/environment`, and removal of that OPFS folder where local user data is cleared.

Until then, a reload in the served app loses custody, and the next Save announces a rewrite.

## Gap 9: font file upload and embedding

- A selected text object offers "Use a font file…" (en, de). The picker takes a `.ttf` of at most 4 MiB; `embed-font` adds the font and shows the text in it.
- The whole file is embedded (CIDFontType2, Identity-H, `ToUnicode`), not a subset. CFF-based OpenType (`.otf` with `CFF `) is refused.
- `OS/2` permission is honoured: restricted and bitmap-only fonts are refused.
- Fixture and tests: `P/🧪️tests/🔬️unit/🔤️font-file`, read back with lopdf.
- Not checked: the inspector test counts, if any count object action rows, and the picker in a browser.

## Gap 8: non-Latin and right-to-left new text

- Part done in patch 5: text that no bundled face covers now uses a document font that shows all of it, so an embedded file carries further scripts (test with an emoji face).
- Hebrew and Simplified Chinese already worked through the bundled faces.
- Not done: scripts that need shaping (Arabic, Indic, Thai, Khmer and the other ranges of `needs_shaping`) are still refused, also with a user font. They need an OpenType shaping engine; the codebase has none and an external runtime library is ruled out.

## Gap 7: autosave and recovery without a local folder

Read in `🏛️ShellHost` (not run):
- A file opened from disk is kept at open time: its archive is written to the local catalog's folder (`keepArtifactOpeningV1`), the session is attached to that folder, and the catalog rehydrates it after a reload. Audit rows 6 and 7 understate this.
- A new document that was never saved is not kept; the first Save keeps it (`keepOrReattachProgramDocument`). Until then a reload loses it; only the leave warning protects it.
- All of this needs `VITE_S_DATA_DIR`. Without it, opening a local file fails with `natural-file.no-data-folder`.

Open, for the host lane (TypeScript under `🧰️framework`, not this lane's files): call `keepProgramDocument` for a new document on its first acknowledged mutation when a data folder exists.

## Save traces and graft refusals (patch 6)

- `FEATURE-PATCHES/6-remove-save-traces.patch` removes all `DEBUGREFUSE` output from `💾️native-save/🧱️program.rs`. It stacks after `hardening.patch` and patches 1 to 5; `page-tools.patch` still fails on that stack (its conflict with patch 5, not with 6).
- The traced `graft Pages` and `graft Info` refusals are not the appended route: the ordinary graft runs only when the route is not `Increment`. In the served logs (19:50, before the landing) they come from new documents without an original file; the Save then does the whole-document reconciliation, which is the intended fallback and succeeded in the traces. Page appending neither covers nor needs to cover them: there is nothing to append to.

## 2026-12-24: first page-append run and patch 8

- First run that reached the product code: 3 pass, 1 fail (`flat delete`, `🗑️generated/cargo/feature-page-append.log`).
- Cause: the appended save kept the named destination of the deleted page. A destination to a page outside the tree is dropped by both readings, so the lane never looks moved. Outline items and the open action had the same fault, hidden because the reader shows such a target as none.
- `FEATURE-PATCHES/8-outline-after-delete.patch`: when a page leaves, outlines, named destinations and the open action are re-stated; an indirect `/Names` dictionary keeps its other name trees; the reference reader counts dead destinations; the fixture outline got a child item. `land-batch.py check` passes. Not compiled or run.
- Still open: a link annotation on a surviving page keeps its destination to the deleted page (inert; the full rewrite drops it).

## 2026-12-24: Save after a removal (patch 10)

- Found by reading: the cleaned file was never registered as a base (`rewritten_whole` used the decode that retains nothing), so the next Save could only refuse with "rewrites the original". It now retains the clean file; Save writes it whole and never appends to the opened file.
- Silence: not explained by reading. A guest refusal would raise a notice, and none came, so the shell's Save is waiting on something (attach, drain, persist, export or the reference export). Patch 10 ends a save that is silent for 75 s with a localized notice and logs the last step.
- Remove Signatures: the first Save asks ("rewrites …"), the second writes.
- Not compiled or run (Rust and vitest).
