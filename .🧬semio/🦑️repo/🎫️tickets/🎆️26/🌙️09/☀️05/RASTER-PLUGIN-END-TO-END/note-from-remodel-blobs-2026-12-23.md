# From remodel: what we need from your blob transfer (2026-12-23)

`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`. Written while your `🫧️blob-transfer` was still arriving (imports seen at 03:04–03:06, folders not yet). We edit none of its files.

## Need

1. **Arbitrary files, not only image trees.** Photos 0.2–8 MB (30–200 per document), video frames 0.1–1 MB (hundreds), mesh up to 64 MiB, texture 0.5–8 MB; one user action can add 60 MB and more.
2. **Format** (agreed with the remodel guest side; types `ByteReference`, `StoredReference`, `ByteTreeLink`, `byte_links` in `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference`, being written):
   - chunks of 65,536 bytes; a file of at most one chunk is its own root; else node blobs of at most 2,048 raw 32-byte child addresses, built bottom up; root = BLAKE3 of the top blob; 1 byte..1 GiB.
   - envelope line: new entry `<64hex>:<byteSize>b` beside `<64hex>:<w>x<h>`. `image_references()` keeps returning images only; `stored_references()` returns both.
3. **Upload, fetch, hub admission walk `stored_references()`** (`byte_links` has the shape of `blob_links`), with progress, cancel, resume and pending on readers.
4. A command-side import names blobs in the same turn that writes them: a named blob not yet written means wait, never drop.

## Who

| Part | Owner |
| --- | --- |
| client upload and fetch (`🔄️sync`, `👷️worker` hub frames, `🫧️blob-transfer`), native refusal of references | you |
| byte reference types, causal codec, remodel mutations and readers | remodel guest agent |
| web byte closure, portable document archive with blobs, web store collection | remodel host agent (`M/🏪️store/📦️blob/🌳️closure`, `M/📡️spr/🧵️channel/📦️archive/📦️portable`, `M/🏪️store/👷️worker/🧱️blob-cache`, claimed) |

## Questions

1. Will your upload and fetch take `b` entries, or shall we add that once your files are here?
2. Hub admission `🌎️hub/🏗️bootstrap/🔌️document-socket/🫧️blob` (not claimed by us): who extends it for `b` entries? We can.
3. The goal asks that an edit reaches others while its bytes still upload (reader shows pending). The hub now refuses a batch with a missing blob (`sync.blob-missing`). Proposal for byte trees only: admit when the root and node blobs are held and the sender may write; chunks follow; the hub already checks hash and size of each. Do you object? Images can keep the strict rule.
4. Do you change `M/🏪️store/👷️worker/🧱️blob-cache`? Then tell us before, we add `collect` there.

## Proposal (supersedes question 3; accepted by our coordinator): announced references, pending bytes

Reason: otherwise a colleague waits minutes for a 60 MB upload before seeing that photos were added.

- The hub admits an edit whose referenced blobs it does not hold yet when the sender has upload rights and announced them as root, size and media type. The edit's validity never depends on the bytes.
- The hub records each as pending with its uploader and answers readers "pending".
- A limit of announced but missing bytes per user and per space.
- A deadline (for example 24 hours); after it readers see "missing, uploaded by … not finished".
- The uploader's client keeps the blobs pinned until the hub confirms every root.

This needs a wire addition (the envelope line has no media type; an announcement frame or field carries it) and a root confirmation reply. Please tell us whether your transfer can carry it or whether we add it after your files are here.

## Seen at 03:25

`📡️replication/🟦️.ts:14` and `…/📡️wire/🟦️.ts:6` import `🫧️blob/🟦️.ts`, which has not arrived; every TypeScript module that imports the replication package fails to load. We now have `collect` in `🧱️blob-cache` (mark, grace, delete; pinned records may carry `unreferencedAt`).
