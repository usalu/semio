# PDFs up to 100 MB: result (in progress, 2026-12-22)

Design: `LARGE-FILES-DESIGN.md`. **A 100 MB PDF does not open yet.** Export and archive transfer are written; opening is not lifted.

## Limits

| Stage | Before | Now | Single source |
|---|---|---|---|
| Export stream | see design | 128 MiB (32,768 chunks of 4 KiB) | segmented-download contract, read by every host and by the snapshot and linked readers |
| Snapshot and linked read | 32 MiB of their own | the export contract | `SEGMENTED_DOWNLOAD_CONTRACT` |
| Archive read | one reply holding the whole archive | 4 MiB windows, 128 MiB in total | `📦️archive/🪟️window` fixture, replayed by Rust and TypeScript |
| Archive reopen | see design | 128 MiB in total, contiguous command 4 MiB, cold pair 2,048 pages, history 16 MiB of its own; written, Rust not compiled | archive schema |
| Hub checkpoint pair, bootstrap, atomic checkpoint | 64 MiB | 128 MiB (32,768 records of 4 KiB; hub chunk store 512 chunks); written, Rust not compiled | their own constants, Rust and TypeScript, held together by shared fixtures |
| Source file | 9,437,877 B paged, 16 MiB selected | unchanged | `natural-source-limits.json` (main session) |

## Design correction

- The archive read needs no new wire tags and no channel version change. It is a `MediaOut` request on the reserved port `semio.document.archive`; request and reply descriptor are three varints (witness, total, offset).
- The program keeps nothing between two windows. The witness names the document state; a changed document ends the read with `plugin.document-load.changed`, and the TypeScript client starts over, three attempts in total. The wgpu Rust host reports the change as a fault and does not retry.
- The older whole-archive command (`ReadDocumentArchive`) is no longer sent by any host found in the sources. It still exists on the wire; removing it changes the channel version.

## Memory

- Archive read in the program: the Pack is no longer cloned. A native test over a 100 MiB document asserts at most 4 MiB requested per window (result pending). The reply frame is still copied while it is encoded, a few windows at a time.
- Whole route for a 100 MB image PDF: 220 to 300 MB of the program's 512 MiB is a **computed estimate, not a measurement**, and assumes the open work below.

- Browser worker per hub transfer of a full 128 MiB pair, **computed**: about 129 MiB reading, 257 MiB decoding, up to 512 MiB while hashing or publishing. Hub: about 260 MiB per pair served.

## Verified by running

- `archive-window.test.ts`: 6 pass. App channel client and codec suites: 124 pass. Wgpu package integration: 31 pass.
- Snapshot reader, linked read ledger, linked blob: 3 pass (`large-files-snapshot-reader.test.ts`).
- 128 MiB minus one byte through the generated worker: 1 pass. ShellHelpers component: 12 pass. Construction contract: 1 pass.
- `wgpu-browser-media`: 23 pass, 2 fail because Playwright's Chromium is not installed.

- Archive reopen limits (run by the implementing agent, not repeated here): 77 bun tests, 132 renderer tests and 145 OS tests pass; 6 fail (load gate fake without `openDocumentSessionsRef`, 4 on the channel version, 1 command-window message).

- Hub caps (run by the implementing agent, not repeated here): checkpoint pair 36, descriptor digest 8, replication 26, worker laws 23 pass; worker and backbone suites 184 pass and 5 fail (the same five as above); hub integration, filtered, 3 pass and 1 fails.
- That hub failure: the canonical pair contract test expects 10 frontier cases, the fixture has 11, and its inline rule accepts `edited-commit-ahead`, which the fixture refuses. Not changed; the rest of that test did not run.
- No full TypeScript typecheck was run.

## Failing, outside the files changed here

OS suite, first full run: 16 failures. Two were stale expectations in the app channel client suite and are fixed. The other 14 are in action handoff (channel version), actor transport, worker wire, `artifact bootstrap atomic restore` and `browser actor command windows`; not diagnosed, only the last two were run again.

## Not proven

- No Rust edit of this task has been compiled yet; the runs wait for the shared lock.
- Nothing was checked in the browser. After the rebuild run `sweep-production.ts`, step `heavy-100mb`.

## Open

1. Source ceiling 100 MiB, custody-first import, stream bodies shared with the custody file. Needs `📥️import`, `natural-source-limits.json` and `natural_decode_contract` (main session; question sent).
2. Save by sharing custody pages instead of copying them. The framework side (`push_shared_original`) is written; the custody must hold `Arc<Vec<u8>>` pages.
3. `PagedBytes::clone` copies every page, so each whole-snapshot clone of a 100 MB document costs 100 MB again. Shared stream bodies (point 1) are a precondition for staying below 512 MiB.
4. A cold pair reserves pack and history as two contiguous blocks outside any grant.
5. Archives over 4 MiB with members are refused on reopen.
6. Images that decode to more than 128 MiB stay refused.

### Open for documents synchronized through the hub (not needed for a local file)

- Uploading the original file is capped at 1 MiB (`UPLOAD_BYTES` in `📡️wire/🧬️original`, `HUB_BLOB_MAX_BYTES` in `🏗️bootstrap/🪞️pair-blobs`).
- Network budgets per minute are too small for one full pair: 128 MiB in the wgpu shell, 80 MiB in the MCP remote driver.
- `AUTHORITY_MAX_CODEC_TEXT_BYTES` is 64 MiB and may refuse the check-in of a large snapshot.
- Fixed deadlines, untested at this size: pair request 30 s, worker bootstrap 15 s, hub rebootstrap 15 s.
