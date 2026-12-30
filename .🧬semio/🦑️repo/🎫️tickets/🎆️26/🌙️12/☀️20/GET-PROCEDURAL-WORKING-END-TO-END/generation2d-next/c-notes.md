# 🔗️ Content references: steps 1 and 3 (patches only, DO NOT APPLY before approval)

`F` = `🧰️framework/🔨️modules`. Design: `../content-reference.md`.

## Patches

| Patch | What | Apply |
|---|---|---|
| `c1-content-tree.patch` | `F/📦️content`: reference `{hash,size,mediaType,name}`, 64 KiB blob tree (`🌳️tree`), blob store, transfer, TS + Rust, fixtures | `patch -p1 -F0` at the root |
| `c1b-content-crate.patch` | optional: crate `semio-framework-content` (new `Cargo.toml` + one root member line) so the Rust runs at all | after c1; needs a lock refresh |
| `c3-content-read.patch` | `F/📦️content/📖️read`: page cache, host feed, receipts, progress, cancel, en/de states; one line in the schema document index | after c1 |

None is in `apply-all.sh`, which reports them as "not part of this run".

## Users of the existing chunk store (moving it onto the tree)

**No code outside `F/📦️content` imports it, in TypeScript or Rust.** The only users are:

- its own tests `🧪️tests/🟦️.ts` and `🧪️tests/🦀️.rs` (rewritten)
- its probe `📏️probe/{🟦️.ts,🦀️.rs}` (imports only `ContentFault` and `ContentMediaType`; unchanged)
- the generated shard `…/🗣️dsl/✨️derive/🗂️schema-document-index/🧰️framework/🔨️modules/📦️content.json` (names the schema path, `$id` unchanged)

The return-content modules of `F/🎠️kernel` also carry a `📦️content` folder name but are unrelated. So the chunk store was replaced, not kept beside the tree. The module was written on another machine on 22-23 Dec and may still be in progress there: agree with its author before applying.

## What changes and why

- `digest`/`byteSize` become `hash`/`size`, `name` is new. 256 KiB chunks exceeded the hub's 64 KiB blob cap, so the store now holds blobs of at most 65 536 B: leaves and index blobs of up to 2048 raw child hashes. Depth follows from `size` (none, one above 64 KiB, two above 128 MiB).
- `hash` is the root address, so above 64 KiB it is no longer the BLAKE3 of the file.
- `mediaType` is open (`model/step` and so on). Images keep 64 MiB and fonts 32 MiB, everything else 512 MiB. A malformed type is `content.reference-invalid`; `content.unsupported` is now the decoder's refusal.
- `name` must be 1 to 255 UTF-8 bytes (the design gave only the upper bound). JSON Schema counts characters, so the byte limit is enforced by the parsers.
- **Correction to the design:** identity is `(hash, size)`, not `hash` alone. A small file whose bytes equal another file's index blob has the same hash. The import cache key must be `(hash, size, options, decoder id, decoder version)`.
- Read door: `evaluate` answers `need {hash, offset}`, the host writes one verified leaf, the component answers a receipt. States are `loading`, `unsynced` (a missing page, retried with 500 ms to 30 s pauses), `cancelled`, `damaged`, `unsupported`, `too-large`, `ready`.
- Progress counts distinct bytes delivered, so a random-access decoder may finish below 100 %.
- A decoder must be resumable. The host only detects a repeat of the page it just wrote, not a two-page thrash.
- Not wired: no binary lane (4a), no WIT or `blob-load` change, no extension calls it yet. Hub and replication are untouched.

## Hub cap and quota (from the source)

| Limit | Value | Where |
|---|---|---|
| blob size | 65 536 B | `ARTIFACT_CAS_BLOB_MAX_BYTES`, `BLOB_BYTES_MAXIMUM` |
| space quota | 4 GiB, shared with image tiles | `ARTIFACT_CAS_BLOB_DEFAULT_SPACE_QUOTA_BYTES` |
| addresses per presence query / fetch | 1024 / 64 | `BLOB_QUERY_MAXIMUM`, `BLOB_GET_MAXIMUM` |
| deletion | none ("nothing deletes one") | `chunk-cas/🫧️tile-blob` |

- A 100 MB file is 1526 leaves + 1 index, so 2 presence queries and at least 24 fetches. About 42 such imports fill a space.
- A 512 MiB file is 8192 leaves + 5 index blobs. At most 7 fit beside their indexes (8 would be exactly 4 GiB of leaves alone).
- **Open, no hub blob removal this round:** undone and replaced imports stay charged. Collection has to respect retained history.

## Checked, and not

- TypeScript (bun 1.4.2 on a scratch copy): 16 tests pass, 207 assertions; `tsc --strict` is clean. Oracles: `@noble/hashes`, Ajv, sharp.
- Rust (one standalone `rustc` run in scratch, no cargo): compiles without warnings, 10 of 11 tests pass. The failure is the unchanged image orientation test, because `encoded_orientation` was stubbed in that run.
- The 115 patches of the `apply-all.sh` list apply on a scratch copy, patch 00 included. c1, c1b and c3 apply in order with `-F0`; c1 and c1b also pass a dry run on the live tree.
- Not run: cargo, clippy, repo tests, taxonomy normalization for the new folders (`🌳️tree`, `📖️read`, `📦️packages`), schema index regeneration.
- The Rust test of two index levels hashes 128 MiB several times, which may be slow in a debug build.

## Left for later
Steps 2 (upload, admission, `references()`), 4, 5, 6 wait for a green compile. Moving images onto the same reference is last.

## Review of c1, c1b, c3 (23 Dec, scratch only)

Fixed inside `c1` and `c3` (`c1b` unchanged):
- **Identity `(hash, size)` in the read door** (was `hash` alone in both feeds: a file whose bytes equal another's index blob collided). `need`, `writeContent` and the page cache carry and check `size`; the receipt's `size` is checked. The design's `need {hash, offset}` / `writeContent {hash, offset, bytes}` therefore gain `size`. `referencedContent` sorts by hash, then size.
- **Cancel:** `awaitContent` slept out its pause (up to 30 s) after abort; `pauseFor` missed an already aborted signal (now one `contentPause` in the schema module); `transferContent` rejected while other workers still wrote and reported; `ingestContent` returned a reference when cancelled after the last leaf.
- TS builder counted a leaf whose write failed. Three clippy warnings under the workspace lints.
- Tests added: cancel/pause/no stragglers (TS), index-bytes-as-a-file (TS, Rust), need without `size` (fixture).

Verified:
- The one failing Rust check was the stub: with the real `🧭️orientation` source all tests pass (before fixes 11/11).
- After fixes: Rust c1 alone 7/7, c1+c3 12/12; clippy-driver with the workspace lints is clean. `rustc`/`clippy-driver` on the crate alone; `serde_json` and the raster crate were scratch stand-ins (no crate sources on this Mac), so cargo resolution is still unproven.
- TS with node 24 and a `bun:test` stand-in (no bun here): c1 alone 12/12, c1+c3 18/18; `tsc --strict` clean.
- Fixture roots, leaves, indexes, the two-level zero file and layouts recomputed separately with `@noble/hashes`: no mismatch.
- c1, c1b, c3 apply with `-F0` on a copy of the current module; no other ticket patch touches it.

Open: a wrong `size` with the same tree shape is caught only when the last leaf is read; a feed reports a cancelled read as `cancelled` only if the component has not answered `done` first.
