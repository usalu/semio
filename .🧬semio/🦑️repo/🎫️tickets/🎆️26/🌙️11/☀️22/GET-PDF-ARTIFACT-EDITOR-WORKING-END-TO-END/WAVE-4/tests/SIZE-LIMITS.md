# 📏️ PDF edits that can exceed 256 KiB in one operation (read, not measured)

Limit: `DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES` and `…_PAYLOAD_BYTES` are 262144 (`🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🦀️.rs:139-145`); the edit writer refuses a diff or inverse field above it (`🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧵️operation-wire/📤️edit/👁️.rs:34`).

`B` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base`, `P` = `B/✏️editor/🖼️page`.

## Page program writes (both sides whole)

`SetPageContent` carries the new program in the diff and the old one in the inverse (`B/🧬️schema/🧬️mutations/✏️set-page-content/🦀️.rs`, `diff` and `inverse`). Any edit on a page whose encoded program is above about 128 KiB cannot be saved, however small the change.

| Edit | Where |
| --- | --- |
| Move, resize, delete, recolour, restyle an object; insert a shape or text | `P/🖱️object-edits/🦀️.rs:64,123,179,231` |
| Arrange, align, duplicate | `P/🖱️object-edits/🔀️arrange/🦀️.rs:259,292` |
| Text block editing, replace one hit | `P/🖱️object-edits/✍️text-edits/🦀️.rs:21`, `P/📝️page-text/🦀️.rs:284` |
| Replace all (one program pair per page hit, summed) | `P/🖱️object-edits/✍️text-edits/🦀️.rs:430` |
| Cut, paste | `P/📋️clipboard/🦀️.rs:397` |
| Stamps, headers, watermarks (every page of the range, summed) | `P/🔖️page-stamps/🦀️.rs:147` (removal `:59`) |
| Insert or replace a picture (appends to the program) | `B/✏️editor/📄️document/🖼️image-authoring/📸️jpeg.rs:150` |

## Whole pages (`ReplacePage`: old and new page; `InsertPage`: new page)

| Edit | Where |
| --- | --- |
| Annotation and markup edits (page with all annotations, program included) | `P/🔖️annotation-edits/🦀️.rs:445` |
| Page box, rotation and other page properties | `P/📄️document-edits/🦀️.rs:159` |
| Delete a page that others link to (rewrites linking pages) | `P/✍️authoring/🦀️.rs:1097` |
| Merge and replace page (all added pages in one edit) | `P/✍️authoring/🦀️.rs:1437` |

## Byte carriers

| Edit | Where |
| --- | --- |
| Attach a file (bytes in the diff); remove one (bytes in the inverse) | `P/🧭️navigation/🦀️.rs:206,213` |
| Merge: carried objects (images, fonts) and attachments | `P/✍️authoring/🦀️.rs:1434`, `P/✍️authoring/🧳️carry/🦀️.rs:103` |
| Embed a font (font program) | `P/🖱️object-edits/🦀️.rs:201-202`, `P/📄️document-edits/🦀️.rs:19`, `P/🎨️resource-edits/🦀️.rs:22` |
| Remove an unused resource object (object in the inverse) | `P/🎨️resource-edits/🦀️.rs:29` |
| Large photo (up to 7.5 MiB of source parts in one edit) | `B/✏️editor/📄️document/🖼️image-authoring/🧩️graph-edit.rs` |

Outline, form and catalog entry writes carry the old and new whole structure too (`P/🧭️navigation/🦀️.rs:131,171`, `P/🔖️annotation-edits/🦀️.rs:107,400`); only very large forms or outlines reach the limit.

## Consequence

The photo at 7 MB fails for this reason or the WorkLimit before it: one edit above 256 KiB cannot be stored whatever the insert path admits. No PDF test goes through the store's batch encoder, so none catches it. A fix belongs in the store (an edit spread over several batches) or in smaller operations (program splices instead of whole programs).
