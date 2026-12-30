# Picked bytes without base64: the staged original-media route (design, patch NOT written)

`E` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor`. Read, not run.

## Pickers

| Action | Route today | Declared limit | Where |
| --- | --- | --- | --- |
| insert / replace image, paste, drop | `read_as: None`, staged raw pages | 7,680 KiB | `E/📄️document/🖼️image-authoring/📂️picker-work.rs:62` |
| attachment | data URL | 16 MiB | `E/🖼️page/🧭️navigation/🦀️.rs:183` |
| embed font | data URL | 4 MiB | `E/🖼️page/🎬️actions/🦀️.rs:496` |
| merge, replace page, compare | data URL | 16 MiB | `E/🖼️page/✍️authoring/🦀️.rs:1699` |
| sign (PKCS #12) | data URL | 256 KiB | `E/🖼️page/🔏️signatures/🖊️signing/🦀️.rs:50` |

Effective today for the data-URL routes: the reassembled data URL must fit one command (65,536: about 48 KiB of file; 524,288: about 390 KiB). The signing key file also crosses it above 48 KiB.

## Limits after the change

- Staged media: 8 MiB (`RAW_MEDIA_BYTES` = `COMMAND_MAXIMUM_BYTES` = `GUEST_HOST_ANSWER_CEILING_BYTES` = 8,388,608).
- Attachment, font, merge, replace page, compare: 8 MiB. **18 MiB merges cannot go this way.** Keeping them on import chunks does not help: those end at the command limit. Either raise the staged-media ceiling (framework, host and guest) or cap merge at 8 MiB. Recommended: cap at 8 MiB for release.
- Notice beyond the limit comes from the host before reading (`max_file_bytes`, `import-size-limit`, English and German already exist in `🧾️transfer-checkin-tutorial/🟦️.ts`).

## What the patch has to add (per purpose, not image-specific today)

1. A picker work like `PngPickerWork` (`📂️picker-work.rs`): `RawMediaIntent::issue` with the target words, `RequestFileOpen { read_as: None, max_file_bytes }`.
2. A reserved job like `PickerPngWork` (`🧵️reserved-picker.rs`) whose format step reads `OriginalGuestMediaInput` in funded slices into the builder's input and calls the existing builders (`add_attachment` or slice B's append operations, the font embed, merge). PNG's `PngFormatWork` cannot be reused: it is a decoder.
3. Tool contract, native factory, command roster and picker-custody declaration (today only `import-local-image`, `E/🦀️.rs:205-214`).
4. Names and purpose (file name, page, selection) do not fit the eight target words; they need their own retained carrier. This is the open design point.
5. Laws: pages, exact bytes, one byte over, Cancel mid-staging.

Slice B is needed first for attachments (`append-attachment-data`, `large-pages/SLICES.md`). Every owner here is a funded retained type with drop assertions, so this must be written where it can be compiled.

## Why 64 to 256 KiB die in 3 s and 1 MiB runs for minutes

Same check for all, at the end of the guest's work on the reassembled argument. The work before the check grows much faster than the file: small files reach it in seconds and die, large ones were still on the way when observed (and the old shell ran them at 4 turns a second). Which guest stage is slow is not identified.
