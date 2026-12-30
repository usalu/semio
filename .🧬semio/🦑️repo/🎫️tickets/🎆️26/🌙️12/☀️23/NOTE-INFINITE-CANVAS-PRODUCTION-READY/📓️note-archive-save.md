# Note with pictures not reopening after a reload (25 Dec)

## Cause (proved)
`🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs` armed `LoadDocumentArchive` with `None` as the paged parent.
The command decoder (`📡️spr/🧵️channel/🧩️command-decode/🎟️original`) moves pack and history out of the command once one is longer than 1 MiB (`ARCHIVE_PARENT_CONTIGUOUS_MAXIMUM_BYTES`), into `owner.archive_parent_pages_mut()`, which had no caller. The admission then saw an empty history: `plugin.document-load.incomplete`.
- Every app, not only Note: any stored document or imported archive with pack or history above 1 MiB.
- Data was not lost. 24 pictures of 45 KB: stored record 1,437,708 bytes (pack 2,000, history 1,435,701), byte-for-byte unchanged after the failed reload; the shell marked it unopenable and showed a new blank note.
- 6 pictures (history 362,525 bytes) store completely; 59.6 KB of history per 45 KB picture, so the threshold is about the 18th picture (arithmetic, not measured).
- Fix: pass `owner.archive_parent_pages_mut()` (staged in the session scratchpad `archive-save/`, landed by the coordinator at 01:17). Not compiled or run by me.
- Not affected (read, not run): merge (tag 43 decodes contiguously), checkpoint restore, cold pair, media import.
- The "7,193-byte record" was no evidence: that `large.json` came from an older run.

## Safeguard (TypeScript, in the tree)
- `📁️folder/📏️admission/🟦️.ts`: content and a complete history, within the reader's limits; numbers in one place (`👷️worker/⚙️constants`: 128 MiB archive, 16 MiB history, 8,192 records, 1 MiB per record; raise with the new guest).
- `📁️folder/✍️write`: a refused archive is never written; status names `save-incomplete` or `document-too-large`; the next archive is judged anew. Config facets are exempt.
- Browser endpoint: a replacing write without content or history is refused (422). It checks presence only, not frames: the editor lane's replacement corpus uses stand-in history bytes.
- Shell: en/de failure text and a notice, plus one notice per document at 80 % of archive bytes, history bytes or records.
- The per-record limit is judged on the whole record, stricter than the reader's per-text limit.
- Not done: download of an unreadable stored record (editor lane owns that notice); wgpu native wording for the two new codes.

## Tests
- `📁️folder/📏️admission/🧪️tests` (corpus `🧫️fixtures/🔣️.json`, LEB128 from `@webassemblyjs/leb128`), with browser endpoint and replacement suites: 24 pass.
- Store worker suite: 26 of 26. The two new write tests fail without the fix. Three older restore and facet tests failed also without my change (stubs did not expect `&opened=1`); stubs corrected.
- Shell document-status, document-observer: 17 pass. Saved-state: 6 pass. `tsc` reports nothing for the changed files.

## Speed (old guest, site of 01:11, one Chromium among others)
| picture | visible after | archive handed to the store worker after | messages | shard turns sent |
|---|---|---|---|---|
| 2 | 0.49 s | 0.30 s | 793 | 172 |
| 12 | 1.0 s | 0.20 s | 1,468 | 294 |
| 24 | 2.4 s | 0.36 s | 2,100 | 344 |
- No main-thread long task. TypeScript copying and encoding of a 1.4 MB archive is below 1 ms each.
- The growth is in the guest: turns and bytes rise with the document (inference from the message counts; no guest profile). Candidates needing Rust: the scene document with picture data is projected again on every edit; `document_archive_window` (`🧵️instance/🪢️members/📥️staging/🗃️document-load/🦀️.rs:65`) prints the whole history for every save.
- Saves are already coalesced (`FolderArchivePersistenceV1`, latest wins); no TypeScript change made.
- The journey's 247 s includes its own polling, which parses the whole scene every 150 ms.

## Later in the night
### Limits and warning
- History bytes and records now come from `📡️spr/📜️history/🧬️schema/📏️read-limits.json` (64 MiB, 131,072); only the new guest reads that much. Record 1 MiB and archive 128 MiB stay.
- `DOCUMENT_READER_SAFE_HISTORY_BYTES_V1` 16 MiB (decoder memory, estimated by the native lane, not measured): notice from 12.8 MiB or 80 % of records or archive, an urgent one from 16 MiB; writing continues up to the declared limits. Also told when a stored document is opened.

### Reload time (old guest, unoptimised core)
| stored history | until every block is shown |
|---|---|
| empty note | 2 s |
| 364 KB, 6 pictures | 24 to 26 s |
| 722 KB, 12 pictures | 43 to 54 s |
| 739 KB, 30 text blocks, no pictures | 59 s |
- Computing, not waiting: guest worker busy 44 of 45.7 s, 12 ms without any running task. The cost follows history bytes, not pictures.
- Every guest clock read built a jco task and subtask (about 5 s). Fixed in `🌐️browser-bundle/🏗️materialization/🩹️preview2-shim-patches` (the clock is handed over as a core import), 2 tests. Same site, only `clocks.js` changed: 48.6 s to 43.7 s.
- The rest is the guest: turn, `🔁️cleanup-turns`, mounted archive maintenance (function 68951, "funded archive") and its job worker, much of it in small budget and ledger functions. Decode, replay and first scene are not separated (names are stripped).
- The person sees an empty "Untitled note" for the whole reload; a progress bar appears only once the guest has admitted the command. Belongs to the boot (`🥾️boot`, editor lane): keep it covered, with progress, while a stored document loads.

### Editing
- Old guest, live tree with the new pacing: first picture 0.33 s, 24th 2.06 s. Pacing cannot matter below 15 s.
- Old guest refuses the undo of a 200-block deletion on reload ("original edit op count exceeds declared fields"), as the other lane reported.

### Names on the reload time (12 pictures, old guest)
- 8,925 guest receipts for the load, 4,829 for 6 pictures, stable across runs of different speed: about 87 history bytes per receipt.
- Own time: clock conversion with jco import 17 % (fixed), mounted archive turn 68951 5 %, budget posting 10078/10128/10086 10 %, `document_archive_target` (linear scan of 64 slots, `🪜️maintenance-ladder/🦀️.rs:1117`) 3 %, other ledger, escrow and job-worker functions 1 to 3 % each. Only the top 15 are recorded (the traces were deleted); the rest is spread.
- Proposal: several `decoder.step` calls per crossing with a large byte grant, one settlement per crossing; index the live slot.

## Open
- On the new guest: 24, 60 and 150 pictures; `history-undos`, `history-bulk-delete`, `history-long` (`🐍️journeys-history.mjs`).
- The `-O3` core comparison.
- At how many MiB an edit-heavy note stops opening.
- Watch for `archive admission requires its unchanged Source and donor`.
