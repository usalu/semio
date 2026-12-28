> **GIF: two encoders (23 Dec).** `🔲️pixels/🎞️gif/✍️encode` now holds the other worker's `GifRowEncoder` (banded, mounted by `📤️export`). Ours (resumable `GifEncodeJob`, crate `semio-framework-pixels-gif-encoding`) lives in `🎞️gif/🧵️encode-job/`; `🎨️quantize`, draw's export codec, the pixels TS package, the workspace member and the `raster-encoders` list point there. Open: compare the two and keep one.

# 🧵️ Session report: draw colour, export, import, view (phase A finished, 2026-12-23)

## Failures and open points first

- **No feature is reachable by a user.** Everything written so far is unmounted. No existing source file was edited.
- **No Rust of this session is compiled.** A read-only audit went through the colour, camera, unit, interface size, image adjustment, encoder, swatch, outline and presentation files; it found one real defect (a camera with zoom 0 divided by zero), now fixed in both languages with shared cases. It did not cover all test bodies. A second audit read the PDF import: calls into stdio and the framework match by reading; two loops ignored cancel, and nested colour functions and mask chains of a hostile file were not bounded. Fixed since (budgets, checkpoints), not audited again. A third audit read EPS, the picker, swatch groups and events: one certain compile error in the EPS writer (a leftover function body) and one difference between the languages in trimming swatch names, both fixed. A fourth audit read the export route modules; its six points are fixed. Not audited: the batch file helper, the stream of `importPdf`, and the later changes for large exports. No `repo test-file` run has happened; the queue had waiting work at every look.
- "Hand check" below means: the test file ran under Node with a small stand-in for `bun:test`. It is not a passed test run.
- One agent started `rustfmt` against its brief; rustup installed a stable toolchain (451 MB), which the agent removed. Checked afterwards: only the two former nightly toolchains are installed.
- The colour modules become an own crate, `semio-ui-contract-colour`, so the 32-file limit of `semio-ui-contract` is untouched. Its manifest is written; the main session registers new crates (`📦️new-crates-colour-export-view.md`).
- GIF writing in Rust ends as one implementation: the resumable framework crate is written; stdio's blocking LZW code is removed in phase B and calls it. So phase B also edits and rebuilds stdio `🎞️gif`. The byte equality of both LZW writers is checked only against a JavaScript copy of stdio's code, never against stdio itself.
- WebP files are up to 2.6 times larger than libwebp's on a thin-stroke diagram (goal was 1.5), otherwise 0.98 to 1.20 times.
- The in-repository WebP decoder refuses files with a predictor or a palette, which our own encoder writes. Such an exported file therefore cannot be read back through that decoder. Read, not run.
- `serializer-ids.test.ts` of the export probably fails today for a reason older than this work (`📤️export-formats-plan.md`).

- **EPS:** no real PostScript interpreter has read a file; none is installed here. Only a small test interpreter by the same author has.
- **EPS has no transparency.** Transparent parts become images that include what lies below them. The user learns this from the export description only; the count needs the framework plan `📢️plan-export-notices.md`.
- **EPS is slow with large transparent parts.** The TypeScript writer needs about 13 s for one 2000 x 2000 px part and 27 to 39 s for three stacked ones, which now share one image (before: 34 s and 122 s). 98 percent of that is the shared raster painter, which belongs to the main session; the TypeScript PNG export of the same scene takes 11 s. The Rust writer, which the app uses, has not been measured. Noisy pictures can still hit the 25 MB limit.
- **PDF import** now reads in bounded turns with progress and cancel, up to 16 MiB. Limits: it reads all pages, not only the chosen one; the bounded reader refuses some valid files; preparing one image or font, and planning up to 4000 layers, are single turns. Whether its memory grant suffices is unverified. The general file converter (`PdfIntoDraw`, used when a PDF is converted outside the two commands) still calls stdio's `decode_pdf`, which cannot be interrupted.
- Several PDFs of one drop are one job and one undo step (at most 8 files, 32 MiB, 4000 layers together); failed files are named. The shape for several files is fixed (one natural-file source with a `files` list, `🖼️large-content.md`). This session writes the shared helper `BatchNaturalFileStream` (used by image, raster and PDF import) and the stream of `importPdf`. Two framework changes, both accepted by the main session, belong to it: `finish` must receive the `StepContext`, and the result must be able to name the layers to select. Written with an edit plan (`📚️plan-batch-files.md`), not mounted; one of its 38 edits is incomplete. The native app gets the same route from the main session; until then it keeps one file per step through a temporary job.
- **PDF import into a shared drawing** is limited to about 1 MB per import, very roughly 600 simple paths (estimate). A file above that is left out before anything is published, and the notice names the limit. Every layer and picture is created in `📥️import-pdf/➕️additions`, so `CreateLayers` replaces one function. The other import route (data URL) does not check this yet; it goes away with the paged route.
- **PDF pages:** the pages can be typed ("1-3, 5", "all"); without that, page 1 comes in and the notice states how many were left out. One notice names files left out, failed pages, pages left out and approximated items together, also for several files. Choosing from a list needs two framework additions (`📄️plan-pdf-pages.md`).
- PDF import needs the picture module of the image agent mounted first; no edit list contains that yet.
- Dropping a PDF on the canvas needs a framework change: the shell knows one media port per app.
- **Existing bug, read in the code, not run: pasted and dropped PNG and JPEG images are probably refused.** `pastedMediaImportEffectV1` sets a size limit, so the file goes through `readSelectedFilesBoundedV1`, whose `boundedFileDataUrl` always writes `data:application/octet-stream`; `import_image::source_mime` accepts only `data:image/png` and `data:image/jpeg`. The normal image picker sets no limit and is not affected. Belongs to the main session (images).

- **Open question about undo in the store, not a confirmed bug:** the shared laws say a change's inverse steps are applied in reverse and that the store reverses the whole list once (`📡️spr/🧮️fold/🦀️.rs`, doc of `fold_plan_inverse`; `assert_operation_round_trip`). `replay_mutations` (`📬️store-owners-batch-fold-and-history/🦀️.rs`, `back.reverse();`) and `replay_operation` reverse each operation's own part and append the parts in forward order. For an edit with several operations, or one operation with several inverse steps, only one reading can be right. How undo reads the stored list was not found. A later reading shows a ring of 8 to 16 snapshots kept for undo and replay, which suggests that undo replays instead of applying the inverse steps; not confirmed. The swatch events avoid the question: each has one inverse event.
- The colour-vision option cannot be shown as disabled on the native canvas when the effect does not fit; the plan shows a text on the canvas instead.
- Still described as rules, not as finished code: the import of a picture for a pattern only, the rows of the swatch panel, the text grammars.

- **PNG export refuses more than about 5.5 megapixels, so 3840 x 2160 fails.** This limit exists today: `PngEncodeJob::birth_demand` reserves the worst case (4.5 bytes per pixel) and must stay under `RAW_OUTPUT_LIMIT` (24 MiB) of `📦️owned/🦀️.rs`. Calculated from the code, not run. After the edits PNG and JPEG have no pixel limit of their own, WebP takes 15.3 and GIF 16.7 megapixels; all need the band painter above 4,194,304. The same limit bounds several scales in one export. Planned in `🏔️plan-large-raster-export.md`: PNG and JPEG are written row by row with stepwise memory (ready edits). That is not enough by itself: the painter needs 31.6 MiB at once for 3840 x 2160, which may exceed its memory grant per turn, and it refuses 7680 x 4320 and A2 outright. Both sizes need a painter that works in bands; that change belongs to the main session. **WebP and GIF are worse than planned:** they need whole arrays above the memory grants per turn (1 MiB release, 16 MiB per allocation). They are not mounted until every array is stored in blocks of at most 1 MiB; that is being written. No framework change is planned for it.
- **Every edit anywhere in the document cancels or restarts a long job today** (the check compares the whole document revision; read, not run). Imports must never be cancelled by edits. Planned: each job declares what it depends on (nothing, additions only, or named source layers) and is settled against the current drawing at publication (`🔀️plan-import-rebase.md`). This session writes the contract and the import side; the main session takes outline, boolean and similar jobs. Contract version 2 is released to the job authors. **Split by the main session** (`🏁️after-clean-libraries.md`): step A, ours, in the shared framework batch: the declaration, with exports never going stale; step B, main session: store repairs; step C, ours, after B: settling as contract version 3 (`🧾️step-c-requirements.md`). **Until C is applied, every edit still cancels a running import.**

- **Found by that review, exists today, read and not reproduced:** a remote edit during the original commit path can panic (`MutationDag::clone`); other participants receive an import as one edit per change, not as one step; an error after the first commit write is reported as not published. Owner: agent aae0e2f3a9f80a185 of the main session (step B).

## Features

| Feature (audit row) | Written | Compiled | Tested | Open |
| --- | --- | --- | --- | --- |
| Several export scales (143) | pure modules, ZIP bundle, edit plan with 115 checked edits (`📤️plan-export-route.md`) | no | hand check 4 of 4, bundle 2 of 2 (TS, read back with fflate and Python) | wiring; progress says "2 of 3", not the scale |
| Swatch extraction (70) | pure module | no | no | waits for schema batch 3 |
| Pixel grid (120) | pure module; edit plan | no | no | window option; pixel preview is not planned in detail |
| JPEG export (141) | Rust encoder existed; TS twin, codec choice, edit plan | no | hand check (TS); same bytes as Rust not proven | wiring |
| Outline view (132) | pure module; edit plan | no | hand check 2 of 2 (TS) | wiring; rectangle and lasso selection by outline are in the edit list, untested natively |
| HSL, HSB, CMYK, Lab, OKLCH, HWB input (67, 71-73) | pure modules, picker model, edit plan | no | hand check 5 of 5, picker 2 of 2 (TS) | picker on both hosts (one shared element replaces five native inputs on the web) |
| Swatch libraries, global colours (70, 77) | pure modules with the replay rule in both event orders, schema and panel plan | no | hand check 4 of 4, events 3 of 3 (TS) | schema batches 3 and 4, interface |
| Stroke gradient and pattern, pattern picker (58, 65) | pure modules, edit plan | no | hand check 1 of 1, 2 of 2, 3 of 3 (TS) | wiring; import for a pattern adds the image, the user then picks it |
| Harmony, contrast (74, 75) | pure modules | no | hand check 2 of 2, 4 of 4 (TS) | interface |
| Screen eyedropper (76) | web module, edit plan | no | hand check 3 of 3 (TS, simulated browser interface) | wiring; the native app can only say that it is not available |
| Colour-blind simulation (78) | pure module, edit plan | no | hand check 3 of 3 (TS) | view option; the native canvas needs a new colour matrix pass |
| WebP, GIF export (142) | encoders, quantiser and export codec take bands and give pages, no buffer above 1 MiB; WebP to 15.3, GIF to 16.7 megapixels; computed at 3840 x 2160: WebP about 105 MiB, GIF about 40 MiB; edit lists complete | no | hand check (TS, sharp as decoder): 6, 5, 5, 1 and 4 tests | wiring; above 4,194,304 pixels also the band painter |
| EPS export (142) | writer in both languages, compressed images, helpers shared through `📐️scope-geometry`; edit plan | no | hand checks (TS), own interpreter; not opened in a PostScript interpreter | mount, route edits, count notice |
| PDF import (146) | `importPdf` inserts one group, `openPdf` replaces the drawing; interpreter in both languages; edit plan | no | hand check 41 of 41, pages 4 of 4, pictures 1 of 1 (TS, PDF.js as oracle) | mount, route edits, shared media route of the main session |
| Image adjustments (96) | pure module onto the existing pixel effects; edit plan | no | hand check 3 of 3 (TS) | schema batch 6; the place in the raster lane is not read yet |
| Navigator, canvas rotation, presentation (130, 131, 133) | pure modules; edit plan; list of 83 unrotated conversions (`🔄️unrotated-camera-sites.md`); the two-finger gesture belongs to the paths session | no | hand check 3 of 3, 8 of 8, 3 of 3 (TS) | wiring on both hosts |
| Unit preference, interface scale (177, 173) | pure modules; edit plan | no | hand check 4 of 4, 2 of 2 (TS) | preferences on both hosts; scale of the native interface not planned in detail |

## Paused on 2026-12-23: what is unfinished

No agent is running. Nothing in the lists is half done: `view-preferences.json` and `view-native.json` are valid and empty.

1. **Length unit and interface size as saved settings:** nothing written. The 15 `open` entries of `🧾️edits/view-preferences.json` name every place. About 80 fixtures list all setting keys and need the two new ones. Without this the interface size cannot be reached.
2. **Native navigator and native presentation:** nothing written; designed in `🔭️plan-view-native.md`, nearly down to the edits.
3. **Pixel preview (web and native):** only outlined there. Its job on the mounted scene should be written once the draw libraries can be compiled.
4. **Checker:** both lists still have to be registered after `view-features` in `check-all-plans.py` (owner draw-paths-tools): `("view-preferences", COLOUR, "list", "view-preferences", None),` and `("view-native", COLOUR, "list", "view-native", None),`.
5. **Not written, see below:** the size of the native interface, image adjustments in the raster lane, swatch panel rows, import of a picture for a pattern only, step C.
6. **PDF import** needs `tools` (draw-paths-tools) applied first: the shared-edit limits come from the tool crate, `semio_s_artifact_draw_drawing_editor_tool::edit_limits`.
7. **Band painter:** three changes to its `bands` list were requested on 2026-12-23 (drop its `next_row`, call `next_row()` without argument, bands for all raster formats). All three are in the list now (read, not compiled).
8. **Never run:** any Rust of this session, any `repo test-file`. The scripts of the hand checks are in the shared notes folder, `colour-export-view-checks/`.

## Phase B: order

The edits that count are the JSON lists in `🧾️edits/`; `python3 -I -B check-all-plans.py` applies all plans of all sessions in memory, in the planned order, and reports conflicts. On 2026-12-23 my lists hold: colour modules 3, encoders 17, EPS 30, export route 120, view features 223, PDF import 44, colour interface 158, view mounts 9, export notices 56, step A 13, batch files 47. All find texts match after the edits of the other sessions, except two in the colour interface that only wait for a file move the checker does not carry out. The view features themselves (`🔭️view-features-plan.md`, sections 1 to 7) are not yet a list. Re-read every anchor right before editing.

1. New crates and dependency edges, then the lock (main session): `📦️new-crates-colour-export-view.md`
2. Mounts of the pure modules: `🎨️colour-modules.md`, `🗜️raster-encoders.md` (this also moves stdio's GIF writing), `🔭️view-features-plan.md` step 0
3. EPS: `📜️eps-export.md`; then the export route: `📤️plan-export-route.md` (115 edits)
4. PDF import without the file route: `📥️pdf-import.md`
5. Colour interface without swatches: `🎨️plan-colour-interface.md`, sections 1 to 4
6. View features: `🧾️edits/view-features.json` (after `view-mounts`), then `view-preferences` and `view-native` (not written yet, see "Paused")
7. Shared framework batch, after draw-paths-tools: export notices, batch files, step A of `🔀️plan-import-rebase.md`
8. Schema batches 3, 4 and 6: `🎨️plan-swatch-schema.md`, `🎨️colour-persistence-design.md`; then swatch panel, swatch extraction, image adjustments
9. Step C: `🧾️step-c-requirements.md`, after the store repairs of the main session

Known limits of the view features: presentation shows one page, because a drawing has one artboard; other people see a turned view as if it were upright; the viewer's canvas does not turn.

Not planned as exact edits: the size of the native interface, image adjustments in the raster lane, the swatch panel rows, import of a picture for a pattern only.

## Test files

The main session runs them; this session starts no `repo test-file` run until told otherwise.

Ready (new, unmounted, TypeScript; none run with `repo test-file` yet):

```text
🧰️framework/🔨️modules/🖱️ui/🧬️contract/🎨️colour/🌈️spaces/🧪️tests/🔬️unit/🟦️.ts
🧰️framework/🔨️modules/🖱️ui/🧬️contract/🎨️colour/🎡️harmony/🧪️tests/🔬️unit/🟦️.ts
🧰️framework/🔨️modules/🖱️ui/🧬️contract/🎨️colour/♿️contrast/🧪️tests/🔬️unit/🟦️.ts
🧰️framework/🔨️modules/🖱️ui/🧬️contract/🎨️colour/👁️vision/🧪️tests/🔬️unit/🟦️.ts
✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎨️fill/📚️swatch-groups/🧪️tests/🔬️unit/🟦️.ts
🧰️framework/🔨️modules/🔲️pixels/🌐️webp/✍️encode/🧪️tests/🔬️unit/🟦️.ts
🧰️framework/🔨️modules/🔲️pixels/🎞️gif/🎨️quantize/🧪️tests/🔬️unit/🟦️.ts
🧰️framework/🔨️modules/🔲️pixels/🎞️gif/✍️encode/🧪️tests/🔬️unit/🟦️.ts
🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/✍️encode/🧪️tests/🪞️twin/🟦️.ts
🧰️framework/🔨️modules/🖼️canvas/📷️camera/🔄️rotation/🧪️tests/🔬️unit/🟦️.ts
🧰️framework/🔨️modules/🖼️canvas/📷️camera/🗺️navigator/🧪️tests/🔬️unit/🟦️.ts
🧰️framework/🔨️modules/◻️2d/📏️units/🧪️tests/🔬️unit/🟦️.ts
🧰️framework/🔨️modules/🖱️ui/🎨️styling/🔎️interface-scale/🧪️tests/🔬️unit/🟦️.ts
🧰️framework/🔨️modules/🔲️pixels/🎛️adjust/🎚️image-adjustments/🧪️tests/🔬️unit/🟦️.ts
✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🎞️presentation/🧪️tests/🔬️unit/🟦️.ts
✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🩻️outline-view/🧪️tests/🔬️unit/🟦️.ts
✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🗜️export-scales/🧪️tests/🔬️unit/🟦️.ts
✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🎨️swatch-extraction/🧪️tests/🔬️unit/🟦️.ts
✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🔲️pixel-grid/🧪️tests/🔬️unit/🟦️.ts
```

Also ready, the PDF import:

```text
✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/📄️document/🧪️tests/🔬️unit/🟦️.ts
```

Also ready, EPS (the first one paints scenes and may take longer):

```text
✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📜️eps/🔖️3.0/✳️any/🧵️write/🧪️tests/🟦️.ts
✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🎟️work/📐️scope-geometry/🧪️tests/🔬️unit/🟦️.ts
```

The last three of the long list were written by an earlier agent and have no result at all, not even by hand. The JPEG file compares with files of its Rust twin only when `JPEG_ROWS_ORACLE_OUTPUT` is set; without it that case is skipped.

Also ready, the export route (the third only after the ZIP stream has moved):

```text
✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🧾️export-runs/🧪️tests/🔬️unit/🟦️.ts
✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🖼️codec/🧪️tests/🔬️unit/🟦️.ts
🧰️framework/🔨️modules/🗜️deflate/🎒️zip/📚️bundle/🧪️tests/🔬️unit/🟦️.ts
```

Also ready, painting in bands: `🧰️framework/🔨️modules/🔲️pixels/🎞️bands/🧪️tests/🔬️unit/🟦️.ts`

Also ready, these six of the colour interface:

```text
🧰️framework/🔨️modules/🖱️ui/🧬️contract/🎨️colour/🎛️picker/🧪️tests/🔬️unit/🟦️.ts
🧰️framework/🔨️modules/🖱️ui/🧬️contract/🎨️colour/💧️eyedropper/🧪️tests/🔬️unit/🟦️.ts
✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎨️fill/🖌️stroke-paint/🧪️tests/🔬️unit/🟦️.ts
✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎨️fill/🧭️pattern-transform/🧪️tests/🔬️unit/🟦️.ts
✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️image/🔎️thumbnail/🧪️tests/🔬️unit/🟦️.ts
✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎨️fill/📚️swatch-groups/🧾️events/🧪️tests/🔬️unit/🟦️.ts
```

## Documents

`🎨️colour-persistence-design.md`, `🎨️colour-modules.md`, `📤️export-formats-plan.md`; to come: `🗜️raster-encoders.md`, `📜️eps-export.md`, `📥️pdf-import.md`, `🔭️view-features-plan.md`, `🔄️unrotated-camera-sites.md`, `📦️new-crates-colour-export-view.md`, `🎨️plan-colour-interface.md` and `🎨️plan-swatch-schema.md`.
