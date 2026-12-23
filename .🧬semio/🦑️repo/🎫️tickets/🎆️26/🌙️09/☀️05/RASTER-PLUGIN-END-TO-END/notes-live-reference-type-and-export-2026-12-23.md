# 🗂️ Reference type, archive roots and orphaned blobs (P4, 2026-12-23)

**No Rust was compiled. Nothing is applied to the live tree.** `M` = `🧰️framework/🛍️products/💻️os/🔨️modules`,
`R` = `🧰️framework/🔨️modules/📡️replication/🎮️mutation`.

## 1. `ImageReference::line` / `parse` are gone

Not half arrived. `R/🧱️byte-reference` and `R/🖼️image-reference` (Rust and TypeScript) and
`M/🏪️store/🔄️sync/🫧️blob-transfer/🦀️.rs` are byte-identical here, on g1-server and on g1-m14 (`repo fleet mesh call … read`):
the change is incomplete on all three, and `semio-os-store-sync` cannot compile on any of them. No claim on the files.

- `framework-blob-transfer-references.patch` (4 files, against live): `blob-transfer` uses `StoredReference`; byte files are
  left out of the image lists, as the TypeScript twin already does. Fixture row and both laws. TypeScript 4 pass.
- S1, stage one and stage two were edited in place (six expressions). The chain with part C applies.

**For part A** (agent `a6ce2c40fb9bc7f7d`): `Mutation::references()` returns `Vec<protocol::StoredReference>`, not
`Vec<ImageReference>`: wrap with `StoredReference::Image(reference)`. Lines are written and read by
`protocol::StoredReference::{line, parse}`.

## 2. What a document stores outside itself (replaces the media port of the first version)

The guest states it on the document backbone, only when it changes: `BackboneMessage::StoredReferences { lines }`.
`framework-document-references.patch` (27 files, against live; also applies after `local-edit-limit`):

- **Parent and members.** The question belongs to the snapshot type: `ArtifactStoreSnapshot::stored_references` (default
  empty); `ReferenceSpaceMember::stored_references` asks each child; `StoredReference::lines` merges them.
- **Native hub snapshot.** The actor secures the named trees before its next folder write and, hub-bound, fetches what is
  not here. Law in the native unit tests.
- **Browser.** The worker notes the list and its folder write sends the trees. `localDocumentArchive` without
  `references` no longer clears them; its TypeScript type is a list now.
- `tiles-switch-references.patch`: raster's snapshot answers with its tile roots; law in the mounted tests.

**Cost.** Before (first version, never applied): one extra guest command and media export per publication (submit, poll,
chunk). After: no extra call. Per turn: a generation comparison per bound instance; only when the document changed, one
walk over its assets and members, and only when the list changed, one message of about 90 bytes per image. A document
with nothing outside itself sends nothing.

TypeScript: list merge, export and read back from the written blobs alone, message round trip and refusal: 3 pass.
Backbone member 3, hub outbox 16, folder images 4, control turn 9: as on live. **Rust not compiled.**

## 3. Orphaned blobs

Accepted; the design with its file list is `design-blob-staging-2026-12-23.md`.

## Over their limits on the live tree already

`semio-plugin-reactor-lifecycle` lib-test (272,294 bytes, 4,673 lines) and `semio-plugin-reactor-turn` lib-test (281,792
bytes) are over before any patch; the references patch adds 152 and 95 bytes to them. They need a split.
`semio-os-store-sync-native` lib-test is at 3,955 of 4,000 lines on live now; the patch adds 15.

## Check copy

`prepare-check-copy.sh <r2> <new folder> <accessor|c|all>`; `all` ran on 2026-12-23 without a reject (the blob-transfer
correction was already live). `refusal.patch` is not part of it.
