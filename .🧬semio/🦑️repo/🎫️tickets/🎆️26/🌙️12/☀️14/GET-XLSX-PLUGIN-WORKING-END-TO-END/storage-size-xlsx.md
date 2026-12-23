# How large an XLSX document gets in the store (2026-12-23)

Measured from the source and from generated files; no component was run.

## What the store form holds

The XLSX native pack holds binary parts as their bytes, every unchanged XML part as its **uncompressed** source bytes, every changed or new XML part as a binary element tree, and the line steps. `DocumentArchivePack` adds the history. The 16 MiB limit (`DOCUMENT_ARCHIVE_MAXIMUM_BYTES`) applies to the raw archive on encode and decode, and again when a kept document is inflated; the paged load also caps `max_total_alloc` at 32 MiB.

## Sizes (openpyxl-generated files, random values)

| Workbook | File | XML uncompressed (= store form) | XML deflated, level 6 / level 1 |
| --- | --- | --- | --- |
| 100 000 numeric cells | 0.72 MB | 3.9 MB | 0.72 / 0.90 MB |
| 1 000 000 numeric cells | 7.2 MB | 39.6 MB | 7.2 / 9.0 MB |
| 1 000 000 cells, 1/4 text | 7.7 MB | 44.6 MB | 7.7 / 9.7 MB |

The store form is about 5.5 times the file for cell data, and about 1 times for pictures. A changed part stored as a tree is somewhat smaller than its XML but of the same order (the demo, 2.8 KB of XML: 2.4 KB pack).

So 16 MiB holds roughly 16 MiB of XML: about 420 000 numeric cells, a file of about 3 MB. A workbook at the open-file ceiling (about 24 MiB of XML) does not fit, nor does any workbook with more than 16 MiB of pictures. Our semio deflate writes fixed-Huffman blocks, so its ratio will be worse than the zlib columns; that was not measured.

## Options

| | Change | Store size | Hub | History | Older readers | Covers |
| --- | --- | --- | --- | --- | --- | --- |
| A. Raise the limit | protocol constant in Rust and TypeScript, mailbox size, history allocation | as now | stores and moves 40 MB where the file has 7 MB | every replace keeps a deflated copy, as now, of a larger document | refuse the larger archive (`TooLarge`); nothing misreads | as far as the number goes, within 512 MiB of component memory |
| B. XLSX pack keeps members deflated | XLSX pack format only (schema hash) | about the file size while unchanged | unchanged protocol, smaller documents | smaller | no protocol change; an older XLSX pack reader refuses the schema hash | cell workbooks up to the open-file ceiling |
| B+. also write changed parts as deflated XML, not trees | XLSX pack format only | about the file size after edits too | as B | as B | as B | as B, and stays so after editing; one codec path for reload (inflate, stepped parse) |
| C. Compress the whole archive on the wire and at rest | protocol, hub, both languages | about the file size | protocol change | limit must move to the compressed size, or nothing is gained | cannot read it | cells, not pictures |
| D. Binary parts as content-addressed blobs beside the archive | protocol, hub, archive members | pictures leave the archive | needs blob storage and collection | copies share blobs | cannot read it | pictures |

## Recommendation

B+ now: it needs no protocol change, keeps the bytes exact (deflate is lossless) and makes the store form follow the file size. Its cost is a deflate of each changed part whenever the pack is written and an inflate on reload, both of which can run in chunks. D later for workbooks heavy in pictures. A only if B+ is measured and found short.

## Decision (2026-12-23): parts compressed inside the XLSX native format

No protocol change. This is the design of `feat-receiver`.

### Format

`[schema, opc (binary parts, content types, relationships without metadata bytes), members, lines]`, where a member is `[path, content type, from the file, length, deflate blocks of the UTF-8 XML text]`. Content types and relationship lists held from the file are members too. There are no element trees.

- **from the file** must be stored. Without it, an edited workbook would look unchanged after a reload, and save would skip completing formula results and pruning a stale calculation chain.
- Deflate in 64 KiB blocks (`deflate_block`), so that writing and reading run in bounded steps.
- Receiver: next part = inflate a block, feed the page-by-page parser (`XmlDocumentCursor::paged`); finish = validate and publish. No tree reader.

### Condition to meet before the format can change

Writing XML text and reading it back does not give every element tree back: an empty text node disappears (`<t></t>` reads as `<t/>`), and adjacent text nodes merge. Today's trees keep both. A document that reloads differently changes its content revision. Either every XLSX mutation must produce documents without empty or adjacent text nodes (a law over all mutations, plus one normalising step where an edit builds nodes), or the text form must carry the difference. The first is recommended.

### To be rewritten (no compatibility layer)

- `📚️examples/🎬️demo/🖼️assets/🗣️.dsl.semio` and `🎒️.pack.semio` (the honesty law in `🧬️schema/🧪️tests/🔬️unit` compares exact bytes).
- `🚪️io/💾️binary/📸️snapshot/📡️.protocol.semio` and `pack_schema_hash` in `📜️artifact-definition.json`.
- Laws that build or read native documents: `🔬️native-document` (and fixture `📕️native-document`), `🔬️model-laws`, `🔬️canonical-save-laws`, `🔌️mounted-store` (Base, Strict), `🔬️derived-composition-unit` (Strict, Transitional), the mutation unit tests. They generate their bytes; only stored expectations change.
- SQLite is a separate form and does not change.

## Buffers over 1 MiB (checked in the source, not run)

| Host | Grant behind a close |
| --- | --- |
| React worker | `ORIGINAL_SELF_ISSUED_GRANT`, 64 MiB release (`🎭️actor/🎟️retained-turn/🟦️.ts`) |
| Native plugin host | `JobFunds::SELF_ISSUED_GRANT`, 64 MiB release; kernel-issued native grants were not traced |
| Hub | no plugin host of its own found; not traced further |
| Law harness | the mounted policy, 1 MiB release |

- Close raises the 1 MiB mounted batch up to the host grant (`covering_close_grant`). Supersede and undo pruning run as maintenance, which does the same (`advance_covering_lifecycle`). A cancelled job closes under the crossing's own grant.
- So a buffer between 1 and 64 MiB does not hang a production host. No shared code was changed; `OpcPart.bytes` stays one buffer.
- One product path refuses large single values: command ingress narrows a decoded value to half the mounted release, 512 KiB (`ingress_pack_limits`, `limits_releasable_within`). This bounds what arrives in a command (a pasted fragment, a picture passed as an argument). It is a refusal, not a hang; whether each such path reports it well was not checked.
- Remaining gap: one buffer over 64 MiB, for example a single embedded file that large. The XLSX memory admission allows it. Whether import already refuses it at allocation was not verified. A per-member ceiling in the XLSX admission would close it without touching shared code.
