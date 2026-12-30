# Photos at full quality

Apply on the live tree after `recovery/2` to `5`, in order, with `patch -p1`. All nine applied to live plus those patches without failure or fuzz. No live source file was edited.

| Patch | Content |
| --- | --- |
| `1-jpeg-passthrough.patch` | JPEG up to 7.5 MiB from picker, paste and drop, byte for byte, kept as raw 32 KiB parts. |
| `2-png-passthrough.patch` | Opaque 8-bit gray or RGB PNG up to 24 megapixels: `IDAT` embedded unchanged. |
| `3-large-preview-placeholder.patch` | Stand-in for large photos; replaced by patch 6. |
| `4-picture-fit-target.patch` | The reduce question targets 7.5 MiB at the original pixel size. |
| `5-save-large-photos-law.patch` | Law: two 7.5 MB photos leave through the paged Save route unchanged. |
| `6-host-decoded-preview.patch` | The browser decodes large photos from their own bytes; grey quad while loading. |
| `7-transparent-png-split.patch` | Every other non-interlaced PNG (alpha, `tRNS`, palette, 16-bit) up to 24 megapixels: split row by row into color and soft mask at save. |
| `8-paged-image-downloads.patch` | "Save image" and "Extract all images" leave through the paged download; all images arrive as one ZIP. |
| `9-paged-exports.patch` | Text, SVG and PNG export and "Extract pages" leave through the paged download too; fixes extracting pages that hold inserted pictures. |

No Rust framework crate changed. Patch 4 changes framework TypeScript (`🛬️media-intake`); warn the owner of that area.

## Save and export

- **Save File and document export are paged.** The shell uses the declared native export: 4 KiB segmented download, up to 128 MiB (`SEGMENTED_DOWNLOAD_CONTRACT`). An existing native-save law already writes 9.4 MB this way. Patch 5 adds two photos (15 MB); it has not run yet.
- **Every download of the 1.7 base editor is now paged** (patches 8 and 9): "Save image", "Extract all images", text, SVG and PNG export, "Extract pages". Up to 128 MiB, no base64 in the result.
- **One command gives one download.** A single file arrives as it is. Several (several images, PNG or SVG pages, page groups) arrive as one ZIP: `images.zip`/`bilder.zip`, `pages.zip`/`seiten.zip` ("Extract pages" always says `pages.zip`; its command carries no language).
- **Images missing or skipped:** with no image in the document, or none that could be written, there is no file and the notice says so (English or German). With some skipped, the archive is named `images-not-extracted-N.zip` (`bilder-nicht-extrahiert-N.zip`) and holds `not-extracted.txt` (`nicht-extrahiert.txt`) with the counts, even when only one image was written. A download result cannot carry a notice beside it; a real notice needs a framework change. The success notice "Images extracted: N" is gone.
- **Bug found and fixed by reading (patch 9):** "Extract pages" copied an image's reference but not its graph parts, so pages with a picture inserted from a file (PNG before these patches, JPEG since patch 1) could not be written.
- Printing still hands the SVG pages to the host in one effect and keeps the 8 MiB ceiling.
- The browser acceptance sweep expects one download per page group; with several groups it now gets one ZIP.
- **Other PDF editors** (1.4 and the a, e, h, ua, vt, x subsets) save through the unpaged route and keep the 8 MiB ceiling. Only the 1.7 base editor registers the paged one.

## Preview

No host change was needed. The host's "document original" port was not used: it reads linked documents (PNG only, 1 MiB, 2048 px), not bytes of this program. A large photo is instead an image layer whose source is the original file as a data URL, placed by the page transform. JPEG above 2 megapixels and PNG above 262,144 pixels go this way; smaller ones keep the decoded preview. The EXIF orientation is set upright in the preview copy only.

- Headless Chromium decodes all 13 JPEG fixtures, CMYK and progressive included, close to libvips (mean difference under 24 of 255).
- These patches change no host file, so they do not conflict with `speed/1-canvas-host.patch`. That patch and `speed/3-paged-canvas-clone.patch` already fail on live plus recovery 2 to 5, without any photos patch; they apply on live alone. Whoever stacks them has to rebase one side.
- The scene carries the photo (7.5 MiB becomes 10 MiB of text, split in 4 MiB resources). Several large photos on shown pages multiply that; not measured.
- Page pictures (PNG export, thumbnails) do not decode such photos and show the grey quad. SVG export embeds the original.

## Progress

**Not built.** The insert runs as a reserved tool job. No such job in the tree reports progress to the host, so it needs a framework path (job preview to the host's task notice). Cancel works. How long an insert takes is not measured.

## Deleted pictures

The notice "Save keeps removed content inside the file" is generic and covers pictures. By reading the code:

- Redaction and "Remove hidden information" rewrite from the typed document and carry no unused object: the photo's parts go.
- Ordinary Save of an **opened** file keeps every object it did not own at load, so a deleted photo's bytes stay in the file.
- Ordinary Save of a document created in the editor lowers only what is used.
- There is no separate "save as rewritten file" command.

Not tested. Redacting a large PNG (above 262,144 pixels) has no decoded samples to work on and is expected to be refused.

## Checked

- Parse check (edition 2021) of the changed Rust files.
- Bun: fixtures read by sharp, image limits, raster fit, Chromium decode.
- The row-by-row compressor of patch 7, compiled alone with `rustc` and read back with Python `zlib`: six inputs equal.
- `validate-photos.py` (pypdf 7.4.2) and `validate-photos.mjs` (pdf.js, sharp) pass on a hand-built sample. They have **not** run on PDFs written by this code.

To run them once the Rust laws pass: `python validate-photos.py <dir>` and `bun validate-photos.mjs <dir>` with the directory the `photos-save-test` job writes (`SEMIO_PDF_PHOTO_OUTPUT`, `/private/tmp/claude-501/s/220557786835/scratchpad/photo-out`).

## Commands for the integration run

**Nothing in Rust has compiled.** The two queued jobs were withdrawn. Run from the repository root with all patches applied. `T` is the ticket folder.

```sh
sh "$T/cargo-gate.sh" photos-test test -p semio-s-artifact-stdio-pdf-image-route -p semio-s-artifact-stdio-pdf-page-editor-tests
mkdir -p "$T/🗑️generated/photo-out"
SEMIO_PDF_PHOTO_OUTPUT="$PWD/$T/🗑️generated/photo-out" sh "$T/cargo-gate.sh" photos-save-test test -p semio-s-artifact-stdio-pdf-native-save-original-tests -p semio-s-artifact-stdio-pdf-page-editor-tests -- large_ --test-threads=1
```

```sh
"$T/🗑️generated/oracle-venv/bin/python" -I "$T/WAVE-3/photos/validate-photos.py" "$T/🗑️generated/photo-out"
cp "$T/WAVE-3/photos/validate-photos.mjs" ./validate-photos.tmp.mjs && bun validate-photos.tmp.mjs "$T/🗑️generated/photo-out"; rm validate-photos.tmp.mjs
B="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures"
bun test "./$B/🖼️photo-passthrough/🟦️.test.ts" "./$B/🖼️photo-passthrough/🟦️.browser.test.ts" "./$B/🖼️image-limits/🟦️.test.ts" "./🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛬️media-intake/"
```

The `.mjs` script is copied to the root so that it resolves `sharp` and `pdfjs-dist`. Patches 8 and 9 add `semio-framework-deflate` to the editor document crate and the page editor tests. The `large_` filter of the second job includes the law for extracting pages from a document over 8 MiB; the other new law runs in the first job.

## Limits to know

- Interlaced PNG stays at 262,144 pixels.
- Publishing about 240 new objects in one edit, then undo and reload, is unproven against the 8 MiB ceiling. This is the largest risk.
- A large PNG is not decoded on insert; a broken stream is noticed by the browser preview or at save.
- Splitting a 24 megapixel PNG decodes it twice inside one save turn; not measured.
- The unused paged JPEG lane (`PdfJpegAdmission`, `PendingDctPlacement`) is still unused.
- `Cargo.lock` is not in the patches.
- The picker job itself has no law: graph writer, graph edit and format work are unexercised.
- The other PDF editors still export inline, under the 8 MiB ceiling.
