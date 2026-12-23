# Tile format (slice S2 of design-tiled-pixel-storage-2026-12-22.md)

`P` = `🧰️framework/🔨️modules/🔲️pixels`. New crate `semio-framework-pixels-tiles` and TS export `@semio-tech/framework-pixels-ts/tiles`, both in `P/🧱️tiles/`. No existing image uses it.

## The two design checks

1. **The design's prefix byte does not fit. I disagree with it.** A raw 128x128 RGBA8 tile is exactly 65,536 bytes; with a `0 raw / 1 deflate` byte in front it is 65,537, over the 65,536 blob and guest request bound. Built instead: the encoding travels beside the bytes (`wrap_blob` returns `(TileEncoding, bytes)`), which the design's `BlobPut { hash, encoding, bytes }` already has room for. Stored bytes are deflated only when strictly smaller, so they never exceed the raw blob. S3 (files on disk) must keep the encoding in the file name, the directory or an index; a header byte inside a 65,536-byte page does not fit.
2. **BLAKE3 exists in the repo, dependency-free, in both languages:** `semio-framework-hash` (`🔏️hash/🦀️.rs`) and `🔏️hash/🟦️.ts`. Both are reused. No runtime library and no new test dependency: `@noble/hashes` 2.4.0, `sharp` and `node:zlib` are already in `node_modules`. The design's "add as dev dependency" is not needed. Python has no `blake3` module.

## Built as specified

Tiles clipped at the edges; entries `0` empty, `1` uniform (transparent with colour is uniform), `2` hash; `SMTR`/`SMTN` blobs; a block of one inline value collapses into the root; identity = root hash. Limits: side 16,384, 64 Mi pixels. Readers verify every address and refuse non-canonical nodes, uniform tile blobs and zero-valued uniform entries.

Jobs `EncodeJob`, `EditJob`, `ReadJob`: `step(.., units)`, one tile, node or root per unit, `progress()`; cancel by dropping (blobs already put are unreferenced). A step that fails on a missing blob leaves the job in place and can be repeated. Blob access is the trait `TileBlobs` (`get`, `put`; TS: a `Map` fits).

Not canonicality-checked: a root that stores a node where an inline block entry was due is refused (the node is refused), but a reader does not check that a referenced tile it never loads exists.

## Files

- New `P/🧱️tiles/`: `🦀️.rs`, `🟦️.ts`, `🧬️schema/{🔣️.json,🦀️.rs,🟦️.ts,🛰️.proto,🔗️.graphql}`, `🌳️tree`, `🗜️wrapper`, `📦️encode`, `✍️edit`, `📖️read` (Rust), `📦️packages/🦀️rust/Cargo.toml`, `🧪️tests/{🦀️.rs,🟦️.ts,🧫️fixtures/🔣️.json}`.
- Registrations: `Cargo.toml` and `🧰️framework/Cargo.toml` (one member each), `📋️build-owners.json` (one owner), `P/📦️packages/🟦️typescript/package.json` (`./tiles`), `P/🧪️testing/🧭️ownership/🔣️.json` (strict root, test root, hash input), `P/📋️project.json` (hash input).
- Ticket: `tile-format-fixture.ts` regenerates the fixture.

## Run

- `bun test` on `P/🧱️tiles/🧪️tests/🟦️.ts`: 14 pass. The oracle builds the tree on its own with `sharp` crops, `@noble/hashes` and its own node/root layout; `node:zlib` produced the deflated stream both languages inflate.
- `tsc --strict` on `P/🧱️tiles/🟦️.ts`: clean.
- Timing, 4000x4000 noise, Bun, two runs on a shared machine: full encode 132 and 297 ms; one 24x24 dab (one tile) mean 1.7 and 3.2 ms over 20 dabs; longest single step 0.34 and 1.05 ms.
- Ownership test: 10 pass, 1 fails: "default task preserves exact neutral compiler and runtime argv" stops with "Original parent Script process invocation required" in the process router, before it looks at the descriptor.

## Not verified

- No Rust was compiled or run. `Cargo.lock` has no entry for the new crate yet, so a `--locked` build needs a lock update first.
- Rust timing is unmeasured (the test prints it and asserts only the blob count per dab).
- The TS deflate direction is decode only (`unwrapBlob`): the repo has no TS compressor.
- Deflate cost per tile is not timed.

# Native blob store (slice S3a)

## Encoding at rest (design corrected: sections 2 and 5)

S2 nodes do not carry the encoding, and they should not: a node's address would then depend on which compressor wrote the child (TypeScript has none), so equal pixels would get different roots, breaking the witness rule and deduplication; the root has no parent and non-tree blobs have no node. Decision: **a stored file holds exactly the raw bytes of its address** and nothing records an encoding. It is the same on every machine by construction. Compression exists only per wire transfer (`BlobPut`/`BlobData.encoding`, S4). Cost: no disk compression; the design's growth estimate is now 260 to 590 KB per 200 px stroke. No S2 code changed.

## Built

Crate `semio-framework-blob-folder` (`🧰️framework/🔨️modules/📁️filesystem/🫙️blob-folder/`, depends only on `semio-framework-hash`):

- `BlobFolder::in_folder(folder)` (= `<folder>/.semio/blobs`), `at(blobs)`, `path`, `read -> Present | Pending` (error `Corrupt` if the file does not hash to its name), `contains`, `remove`.
- `store(&[(address, bytes)], cancelled, progress)`: cancel asked before each file, progress after each; `Ok` means durable.
- `batch()` / `put` / `commit` for blobs produced one at a time. Nothing may name a blob before `commit` returns.
- Write: staged file beside the target, `sync_data`, rename. An equal file is re-synced, a differing one replaced. Shard, `blobs`, `.semio` and folder entries are synced once per batch (Unix; Windows has no directory sync here, as in the event log).

`FileBlobStore` (`🏃️run/🧱️base/📡️channel-ports`) now uses it, so its layout is sharded and writes are durable; `SpaceBundle::blobs_dir` is `<bundle>/.semio/blobs`. Its only constructor call is `SpaceBundle::blob_store`. `get` of a malformed address is now an error. Old flat `blobs/` files are not read (no migration).

`🏃️run/📡️channel-ports/🦀️.rs` is an identical, uncompiled copy of the base file (no `#[path]` names it). Left untouched.

## The one hook for the store actor (not edited)

In the folder save path of the native actor, after the existing repository-root refusal and before the archive or envelope that names references is appended to `events.semio`:

```rust
BlobFolder::in_folder(&folder).store(&blobs, &cancelled, &mut progress)?; // blobs: tiles, then nodes, then roots
```

It blocks, so run it where the event-log append runs. An error means do not append. On load, `read` returning `Pending` draws a placeholder and retries. `blobs` comes from the `references` that S4 adds.

## Tests

- Rust (not compiled): fixture paths; a stop injected before every write and sync step, then "no logged name is missing" and a retry; 8 concurrent writers; wrong, damaged, repaired and pending blobs; cancel mid-batch.
- TS `bun test` on `🫙️blob-folder/🧪️tests/🟦️.ts`: fixture addresses and paths against `@noble/hashes` (1 pass). The on-disk check is skipped until `SEMIO_BLOB_FOLDER_OUTPUT` names an empty directory that the Rust test `fixture_blobs_are_raw_files_at_their_paths` has filled; run Rust first, then TS, with the same value. Not yet run against real Rust output.
- The fixture is generated from `@noble/hashes` alone (`blob-folder-fixture.ts` in the ticket).

## Not verified

No Rust compiled, including the changed `semio-os-run-base`. `Cargo.lock` needs the new crate and the new dependency edge of `semio-os-run-base`. A crash can leave `.*.stage` files, which nothing reads or cleans up, and a shared folder may replicate them. The TS test is not registered in an Nx target. The browser host route and dev route belong to S3b.
