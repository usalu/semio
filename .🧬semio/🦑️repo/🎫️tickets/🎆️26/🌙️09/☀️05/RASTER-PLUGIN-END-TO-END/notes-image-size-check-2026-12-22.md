# Image size check at import and paste (2026-12-22)

`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`. Step B of `notes-missing-tiles-2026-12-22.md`. No cargo build.

## Authority

`X/✏️editor/🎞️reserved-import/🪜️base64/📏️image-storage/🦀️.rs`:

- Folder: `semio_os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES` (16,777,216). Images may use three quarters (12,582,912 bytes as base64), about 2.36 Mpx (1536 x 1536) in an empty document.
- Sync: `semio_os_spr::DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES` (262,144) less 4,096 for the envelope: 258,048 raw bytes (64,512 pixels).
- Over the folder budget: refused, no document change. Over the sync size only: admitted, with a notice.

## Shared or local

From reading: no view, job context or request tells the editor whether the document is shared. So nothing is refused for sync reasons; the person is told it will not sync. In a shared space such an image still enters and others do not get it.

## What the document already holds

Counted: the current assets' pixels, as base64 (the larger stored form). Not visible to the editor: the history log (strokes and their inverses, removed or undone images). The reserved quarter is a guess for it, so a long session can still exceed the archive; the folder store then reports the refusal.

## Entry ways

| Way | Where the check sits |
| --- | --- |
| File import PNG, JPEG, GIF | `X/✏️editor/🎞️reserved-import/📂️file/🦀️.rs` |
| `image:in` media import | `X/✏️editor/🎞️reserved-import/🦀️.rs` |
| Paste, system PNG and layer fragment (one job) | `X/✏️editor/📋️clipboard/📌️paste/🦀️.rs` |
| Resize that enlarges a layer | `X/✏️editor/🎮️commands/🖼️pixel-edit/🦀️.rs` (the retained route) |

The notice is `Effect::Notify`, EN or DE by the view's locale. The refused job completes without mutations.

Dependencies: ingress gains `semio-os-spr` (new workspace dependency), `editor-commands` gains the ingress crate. `Cargo.lock` edited by hand for both.

## Tests

- `bun test .../📏️image-storage/🧪️tests/image-storage.test.ts`: 2 pass. It checks the fixture's limits against the constants' declarations and each case against Node's base64 length.
- Rust test `📏️image-storage/🧪️tests/🦀️.rs` reads the same fixture: not compiled.
- The fixture's rows are labelled per entry way but all drive the one function. No test drives the entry jobs.

## Not met

- Flatten, merge, mask-from-selection and examples create images without this check.
- `transform_image::handle` (the non-retained builder) has no check.
- Fill or paint on a layer without pixels, and stroke or inverse size, are not judged.
- A refused `image:in` import reports success to its caller, with the notice.
- Whether both shells show `Notify` was not checked beyond the React host-effects handler.

## Round 2: real refusals and the remaining entry ways

A refusal is now a job fault, never a `Notify` on success. Code `raster.image.too-large`; the message names the image size, the stored bytes, the free bytes and the largest pixel count, in the caller's locale (at most 224 bytes, the bounded fault report). The person sees the static EN/DE notice of the fault-notice table.

| Entry way | Where judged |
|---|---|
| `image:in`, file import, system and layer paste | `admit_new_image` before the emission |
| resize (`transformImage`) | `admit_resize`, growth only |
| flatten, merge down, merge layers, mask from selection | `admit_mutations` on the finished emission: assets added against assets removed; refused only when the result is over the budget and larger than before |
| loading an example | `admit_document` in `setActiveExample`; numbers only, no locale reaches the handler |

Other refusals of the import and paste jobs:

- `image:in` with a wrong port, schema or wire was published as raw text under a carrier code; it now is `raster.import.media`, with a notice.
- Paste refusals raised as bare identifiers (`raster.clipboard.*`) now carry the identifier as their code.
- Codec refusals already carried `raster.import.png` or `raster.import.base64`; the staged file command already carried `raster.import.png-file`.
- Still under a carrier code with only their sentence: internal failures (lost owner, absent completion consumer, allocation or work-grant limits, "capacity of any turn") and the English staging sentences of the decoder. None of them reports success.

Test: `raster_refused_file_import_leaves_no_layer_or_asset` (`editor/tests/unit/layer-and-camera-laws`) drives `importPngFile` with a 1537 x 1537 PNG (`over-budget-png.json`) to the refusal and checks that no layer and no asset exist. Not compiled or run. The PNG itself is checked with sharp.

### Open: shared or local document

The editor still cannot tell. It would need the host to state the document's replication scope in the job context, next to `view_state`, for both retained and reserved jobs: whether the document is attached to a shared space or sync session (and changes when that happens). With that, a shared document could refuse above `SYNCABLE_IMAGE_BYTES` and a local one could drop the notice.

### Not met

- The person's notice does not name the size: the bounded fault report drops fault parameters, so the framework would have to carry them.
- Merge and flatten count removed assets as freed, but the removed images stay in the history; only the quarter reserved for history covers that.
- Stroke size is unchanged by instruction: step A removes the stored old pixels.
