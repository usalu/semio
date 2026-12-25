# Large content: can a real capture be saved, reopened, undone? (checked 2026-12-23, ~21:15)

Read in source and computed. Nothing built or run. Capture: 60 photos of 12 MP, a textured 500,000 triangle mesh.
`E` = `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`, `K` = `🧰️framework/🔨️modules/🎠️kernel`, `M` = `🧰️framework/🛍️products/💻️os/🔨️modules`.

## Answer

| | Live tree | `~/.rb/pg` (browser build) |
| --- | --- | --- |
| Import the 60 photos | **No.** A 12 MP camera file is refused at import | Yes by the limits (not run) |
| Save (browser, document bound to a folder) | yes by the limits | yes by the limits |
| Reopen (browser) | within the limits; time and guest memory never measured | same |
| Reopen (native WGPU shell) | **No** above 8 MiB | **No** |
| Undo / redo | one edit per import and per Finalize, no byte limit hit; never tested at this size | same |

The playground itself persists nothing (guest memory note); "save" needs a folder binding.

## First limit per item

### 1. Import: live refuses above about 3 MiB per file
- `K/🎞️media-jobs/🦀️.rs:643` `IMPORT_STAGING_MAXIMUM_CHUNKS = 128`, `:578` chunk = 65,536 / 2. So 128 × 32,768 = 4,194,304 data-URL characters, a file of (4,194,304 - 128) / 4 × 3 = 3,145,632 B. A 4 MB JPEG is 5.3 M characters: refused (`file-import.size`).
- Live has a per-action override `import_maximum_bytes` (`M/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs:422`). Raster uses it, remodel does not. `E/🚧️retained-commands/🦀️.rs:56` follows the same default.
- The TS host still admits 1792 chunks = 56 MiB (`M/📺️renderer/…/🛠️ShellHelpers/🎞️media-import/🟦️.ts:151`), so host and guest disagree.
- `pg` and `rm` have 1792 in Rust (older kernel file). HEAD has 128. The next recut of `pg` from live brings the refusal into the browser build.

### 2. What is stored once import passes
- Photos are not kept as picked. `E/🎮️commands/🖼️import-frame-payload` calls `prepare_photo`: long edge 1600 (`reconstruction-params:24`), so 4000×3000 becomes 1600×1200, JPEG at most 1 MiB (`E/⚙️engine/🖼️images/🦀️.rs:209`). Bytes go into the edit as `append-content` ops: 4 KiB leaves, 16 per op, base64 in canonical JSON. No blob is used (`BlobReference`/`blob_port` occur 0 times in remodel).
- One op: 65,536 raw → about 88 KB, under 262,144 (`📡️replication/…/🔗️causal/🦀️.rs:160`).
- One import edit is about 1.34 × stored bytes. Assumed 0.4 MB per still (not measured): 24 MB raw → about 32 MB, under `EDIT_MAXIMUM_BYTES` 67,108,864 (`📡️replication/🆔️ids/🦀️.rs:31`). Average allowed per still: about 830 KB. Worst case 60 × 1 MiB = 62.9 MB → about 84 MB: **over**. About 9 ops per still, 540 in all (limit 8,192 envelopes).
- Remodel declares no `sync_bounded` (default false, `🎮️mutation/🦀️.rs:101`) and has no budget check of its own. Where a streamed import transaction over 64 MiB is refused (before or after recording) was not traced.

### 3. Mesh, texture, Finalize: fits
- Default decimation is 200,000 (`reconstruction-params:173`); 500,000 needs the user's setting. Envelope 1 << 20 vertices and triangles, mesh content 64 MiB, image content 32 MiB.
- `MeshPacking`: position 6 B, normal 2 B, UV 4 B per vertex, index 2 B (4 B if a leaf's span exceeds 65,535), colours unpacked 12 B per vertex if present. 300k vertices: 3.6 + 3 MB = 6.6 MB; 500k with colours and 12 B per vertex more: about 15 MB. Texture 2048² a few MB, dense at most 100,000 × 12 B. Estimate 10–30 MB raw → 13–40 MB canonical, under 64 MiB.
- Tool run: 65,536 provisional ops (`🔨️modules/⏯️tool-run/🦀️.rs:83`); needs a few hundred.
- The mesh publication with a 500k mesh was never finalized live (guest memory note). Grant: remodel declares 2 GiB (`🌎️hub/🧩️compositions/📸️remodel/🦀️.rs:38`), link maximum 512 MiB (`.cargo/config.toml:47`); TS `memoryGrantFor` is in live and `pg`.

### 4. Save and reopen
- Archive = genesis pack + history (`print_document_pack`), so content is stored once. About 24 MB photos + 10–30 MB results, under `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` 83,886,080 (`📦️archive/🧬️schema/🦀️.rs:3`, TS `wire-contracts:26`). Binary size of the history was not measured.
- Genesis pack is small, so the whole-pack receiver (448 MiB bound, `📥️whole-pack.rs:10`) is not hit.
- Native WGPU: `NATIVE_FOLDER_ARCHIVE_REOPEN_MAXIMUM_BYTES` 8,388,608 (`…/📎️local-folders/📥️restore.rs:8`): first limit, hit by about 20 stills of 0.4 MB.
- Whether remodel's child handles produce archive members (at most 256 KiB each, 1,024) was not verified.
- Shared space: not part of this check. The 496 KiB hub WAL needs referenced payloads; TS is in live, the native client was never compiled.

### 5. Undo
- Multi-file import is one tool transaction, Finalize one edit. Inverse of `append-content` is `remove-content` (no bytes), so undo adds only a transition listing ids.
- `apply_command` refuses an edit whose forwards plus inverse exceed 64 MiB (`🛰️history-lane-commands-and-outbound/🦀️.rs`, `EditTooLarge`).

## What is applied where (grep)

| Piece | live | pg | rm |
| --- | --- | --- | --- |
| 64 MiB edit, 80 MiB archive (Rust) | yes | yes | yes |
| the same in TS | yes | yes | no (16 MiB; Rust copy) |
| `ByteBuffer` base64 | yes | yes | yes |
| payload-reference module | yes | yes | yes |
| byte-reference module | yes | no | yes |
| `🫙️blob-port` crate | yes | no | no |
| reactor blob wiring (`blob-port-wire`) | no | no | no |
| tool-run offers (`tool-run-offers-wire`) | no | no | no |
| remodel using blobs (drafts only) | no | no | no |
| import staging default in Rust | 4 MiB | 56 MiB | 56 MiB |
| 2 GiB link maximum (rejected patch) | no | no | not checked |

`~/.rb/work/*/new` holds no change to storage or to the import limit.

## Smallest changes, in order

1. remodel `E/🎛️artifact-editor/🦀️.rs`: `import_maximum_bytes` = 1792 × `IMPORT_CHUNK_BYTES` (or a remodel constant) for `importFramePayload`, and for the video payload action that goes through staging. `E/🚧️retained-commands/🦀️.rs:56` (tools track has this file in `new/`) and its fixture follow the same value. Test first, through the chunked staging path.
2. remodel `E/🎮️commands/🖼️import-frame-payload` + `RemodelingImport` transient: count stored bytes of the open import and refuse past about 48 MB raw with an en/de notice naming how many stills fit. Same check in `E/🧵️reconstruction-session/🎁️products-and-outbox` before publication.
3. remodel laws (new): 60 stills, then a 500k textured mesh finalize; assert op and edit sizes (third-party JSON/base64 as oracle), `document_pack` + reload equality, undo and redo of both.
4. framework `📎️local-folders/📥️restore.rs:8`: reopen bound = `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` (check the paged route in `🗂️kept-open.rs` too), with its test. Only needed for native.
5. framework, only if the live journey shows it: the large-import stall (`📓️large-import-stall-2026-12-23.md`, 38 MB photo, unresolved; 1.4 MB worked).
6. Long term, not needed for this capture: framework `blob-port-wire` and `tool-run-offers-wire`, then remodel photos and results as `BlobReference`. It also removes the 64 MiB ceiling and the second upload copy in history.

## Tests that exist
- `E/🧪️tests/🔬️unit`: `a_detailed_photo_keeps_the_chosen_size_through_import_save_and_reload` (one photo, up to over 6 MB; dispatches the action directly, so it does not pass the staging limit); ignored `a_saved_large_photo_document_loads`.
- `📚️examples/🛰️synthetic-orbit/🧪️tests`: `a_finalized_reconstruction_is_one_undoable_edit` (small: undo and redo).
- Schema: `append-content` leaf laws, base64 `ByteBuffer` laws.
- TS: `📏️edit-size`, document archive `admission.test.ts` and `history-records.test.ts`, portable archive and blob closure (no shell caller).
- Missing: 60 photos, 500k mesh, import undo at size, reopen of a large history.
