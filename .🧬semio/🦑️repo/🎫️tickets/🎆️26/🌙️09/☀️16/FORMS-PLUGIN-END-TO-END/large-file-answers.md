# Large file answers: investigation and plan

Goal: a `file` question takes a phone photo or PDF of up to 10 MB. Today: 640 KiB (`FORMS_FILE_MAX_BYTES`, fixture `✍️answering/🧪️tests/🧫️fixtures/🔣️file-limit.json`).

Status: investigated, **no product code changed**. The limit cannot be raised without three framework capabilities that do not exist. Raising it with only part of them would let a respondent attach a file that the form's author never receives.

## What the framework already has

- Byte files: a content-addressed tree of 64 KiB blobs up to 1 GiB (`🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference`), URL `semio-blob:<root>:<size>b`, with `writeByteFile` / `readByteFile` (progress, abort).
- Browser blob store: `🏪️store/👷️worker/🧱️blob-cache/🗄️store`, pinned blobs are never evicted.
- Picking by reference for **shell file-open commands**: hidden command argument `fileReferenceAbove` and `createByteFileStagingV1` (`🛠️ShellHelpers/🗂️byte-file-import`), used by block, puzzle and shooting.
- Document custody: `Mutation::references()` (envelope reference line, keeps blobs while the edit or its inverse exists), `ArtifactEditor::snapshot_byte_references` / `mutation_byte_references` (portable `.zip` document export and import carry the files).

A forms answer can therefore hold `{name, mediaType, size, reference}` and keep its bytes out of the 1 MiB store edit. Undo, discard and document copies then follow from the framework custody.

## What is missing

1. **Picking inside a form field.** The `file` input (`🗣️Interpreter/📎️file-answer`) does not use the mechanism above. It sends base64 chunks through the `change` binding, and `UI_INPUT_FILE_MAX_BYTES` caps it at 3 MiB (Rust builder and TypeScript). Needed: a UI contract input property (`referenceAbove`), a larger bound for referenced files, and the field writing a byte file with progress and cancel, then handing custody to the document (`trackSubmittedByteFileV1`). The wgpu target needs the same property.
2. **Downloading one stored file.** `DownloadMediaExport` has no encoding that downloads a single `semio-blob:` file under its own name and media type. `deliverByteFileDownloadV1` does the reading, but only the mesh-parts path calls it, with `model/gltf-binary`. Needed: one new encoding in `⚡️host-effects/📤️export-effects`.
3. **The answer file.** This is the blocker. The guest can neither read nor write byte files of this size.
   - Export: the only host-assembled archive with referenced files, `RETAINED_ZIP_ENCODING`, is limited to a total of 3 MiB, 33 entries and needs authored (snapshot) roots.
   - Import: `importForm` / `importTableFile` get at most 2 MiB as a data URL. No host step unpacks an archive of answers plus attachments into the blob store and hands the guest the manifest with references. Without it the author cannot receive the files, and the static site has no server to carry them another way.

## Target design

The answer holds `{name, mediaType, size, reference}` for files above the inline bound and `{..., content}` below it, and the bytes sit in the browser blob store. An answer file with references is a ZIP (`answers.json` plus one member per byte file) that the host assembles and unpacks, streaming, with progress and cancel. CSV, XLSX and JSON tables keep naming the file; the `.zip` document export carries the bytes through the framework's archive byte references.

## Order of work

1. Framework: segmented answer archive (export encoding and import unpacking), with a fixture checked against a third-party ZIP library.
2. Framework: single byte-file download encoding.
3. Framework: `referenceAbove` on the file input (contract schema, Rust, TypeScript, React, wgpu).
4. Forms, in one step: response schema (`FileAnswer` as one of content or reference) and fixture, Rust and TypeScript validation, `references()` on the response mutations, `snapshot_byte_references` and `mutation_byte_references`, hidden `fileReferenceAbove` on `setTryValue` (makes the app declare byte files), rendering and download in Fill Form, Responses and viewer, persisted draft keeping the reference, limit and refusal texts in English and German.
5. Component build and browser check.

Step 4 must not ship before 1 to 3.

## Limits to decide on when building

- One portable document archive holds at most 1024 byte files, 128 MiB each and 256 MiB in total, and `snapshot_byte_references` is enumerated into 1024 rows. A form collecting many files reaches this; export must then refuse with a readable message, or the archive bounds must grow.
- A blob staged for a draft that is discarded or reloaded stays pinned: the blob store has no collector for `byte-file:` holders. No data is lost, storage is not reclaimed.

## Done meanwhile: a photo above the limit is made smaller (React host)

Instead of steps 1 to 5, the `file` input of the React host now shrinks a picture above the field's limit and sends the smaller copy; the limit and the answer format are unchanged.

- Code: `🗣️Interpreter/📎️file-answer/📉️shrink` (`🟦️.ts` steps, `👷️worker`, `🧵️background`), decoding and encoding by the existing `browserPictureCodec`.
- Longest side from at most 4096 px down to 1280 px in steps of 0.8, JPEG qualities 0.85, 0.72, 0.6 at each. An opaque picture becomes JPEG, a transparent one PNG. A picture already under 1280 px keeps its size. An animated GIF becomes its first frame.
- Refusal as before (names the limit): not a picture, not decodable (HEIC outside Safari), the `accept` filter takes neither the JPEG nor the PNG copy, or too large even at 1280 px.
- Files within the limit are sent byte for byte.
- Tests: `🧪️tests/📉️file-shrink` (component tests with a fake codec, fixture `🔣️.json`) and `🧪️tests/📉️file-shrink/🌍️browser` (real Chromium, 12 MP JPEG with EXIF orientation 6, real worker).
- Not covered: the wgpu target, HEIC on a real Safari, the built site.
