# Documents above 8 MiB: design for review (2026-12-23)

State: design only, no patch yet. Reviewed in round 27; **section 0 holds the decisions and overrides the rest where it differs.** Read in the clone of live (`~/.frz/live-1223`, 09:09); nothing built or run. O = `🧰️framework/🛍️products/💻️os/🔨️modules`, F = `🧰️framework/🔨️modules`. Marks: (C) calculated from code, (G) guess, (M) measured by someone.

## 0. Decisions after review (round 27)
1. **No new command.** Documents without members (BIM has none) open through the existing `folder-archive-load`: Begin, Page, Finish, Publish. It checks schema and document id and keeps the guard "the shown document has not changed meanwhile", which the command route lacks. The browser gets a sender. Documents with members stay on the command and its 8 MiB, with a clear refusal, until somebody needs more.
2. **Two paths:** below 256 KiB the command as today, from there on pages. One switch, in `ArchiveTransfer.load` and its native twin.
3. **Ids: hash index, now** (`history-id-check`, being written, for today's builds as well). Batching alone would leave 2e9 comparisons at 32 MiB and 4e12 for a hostile file.
4. **No timer.** A Begin with a newer sequence retires an older, unpublished stage in bounded steps and then takes its place; today it is refused, which would block the folder reopen. Every way out (refused, cancelled, replaced, closed) retires the pages.
5. **The head** (`verified_history_head`) copies and decodes the whole history in one turn. It is made stepped in the same patch; without that the guard stays at 8 MiB.
6. **Memory:** refused at Begin when memory now plus a measured factor times the announced length passes the cap; checked again while pages arrive. The factor comes from the measurement, not from this paper. The 85 % line of the cold pair is only the second check.
7. **Page size** stays 4 KiB at first. Pages are pushed byte by byte, so turns are counted before anything grows (64 KiB would change the receiver, both codecs, the folder reader and the kernel's request limit).
8. **The save guard is the minimum over every way back in,** per destination: hub 16 MiB (cold pair), a folder 8 MiB as long as read-backs are merged by a command (`MergeDocumentArchive`), headless runs 8 MiB, else what paged opening is proven for. So the first gain is for documents kept locally and picked files; **folder documents need a paged merge before their guard may rise.**
9. **Constants:** g1-m11's stage sets the archive maximum to 16 MiB, live has 80. The paged limit gets its own constant, at most the archive maximum, and starts at 32 MiB only after 10.
10. **Laws added:** open 32 MiB, edit, save, reopen, edit, undo; external change of a folder document near its guard; an older stage replaced by a newer one; the document changed while pages arrive; a hostile file with as many tiny records as fit.
Order: (a) id index, folder limit (done in `~/.frz/bim`; live variant to carry); (b) measurement on real hardware; (c) paged open with browser sender, stepped head, memory check, guard still 8; (d) paged merge and paged reading out; (e) raise the guard per destination, each with its round trip law.
11. **A count limit comes before the byte limit:** a document holds at most 8,192 operation ids; then it can neither be edited nor, sometimes earlier, opened (`live-base/history-id-check-1223.md`, "Walls behind this one"). Small edits of 500 bytes reach it at about 4 MiB. Raising the byte limit helps such documents only together with g1-m11's stage `Z/atomic-gesture`. The next walls are 8,192 transitions and about 11,900 replayed edits in one block.
Corrected: "browser needs only the TS twin of the codec" was wrong, it has no sender at all. "Everything else exists" was too optimistic for merge, head and reading out.

## In short
- 8 MiB is the limit of ONE command into a guest (`COMMAND_MAXIMUM_BYTES`, F/📡️replication/📡️wire/🎮️command/📥️ingress). Opening sends the whole archive in one.
- A receiver for archives in pages exists and is used: the event `folder-archive-load`. The native shell alone sends it. We use it for every open.
- Bytes are not the next wall. Opening compares the id of every edit with every earlier one, one scheduler step each. At 9 MiB of small edits this is about 180 million steps (C), minutes (G). It must be fixed with this, and it already slows documents below 8 MiB.
- Realistic: **up to about 32 MiB with this design, 50 MiB on desktops after more work, 100 MiB only when old history leaves the open document.** That last step, the history fold, is already designed by g1-m11.

## 1. The way today
| Step | Browser | Native |
| --- | --- | --- |
| stored bytes | folder record, local catalog, picked file, example: all end in `ArchiveTransfer.load` (F/🧾️app-channel/🧳️archive-transfer) | folder: `📥️restore.rs`; kept, picked, hub: one command |
| into the guest | command `LoadDocumentArchive`, 2,048 pages of 4 KiB = 8 MiB | folder: event `folder-archive-load`, 8 MiB archive, 4 MiB history (own constants); kept 4 MiB; others 8 MiB |
| hub document in a closed browser actor | `stage-cold-pair-page`, 16 MiB, two whole copies in the guest | not used |
| inside | the same stepped load for all: decode history, decode head, decode model, replay, members | same |
| out again | `ReadDocumentArchive`: the whole archive in one turn, no byte limit found; the save guard stops at 8 MiB because more would not open | same |

What the large-edit route brings: `payload_reference`, `payload-transfer`, `actor-payloads` and the hub's `referenced-payload` move single payloads of EDITS by digest. Opening uses them for the newest edits only. They need a blob store on both sides; a guest has none. So opening cannot take that route itself, but it can take the same idea with the receiver that exists.

## 2. Design: stage the pages, then open by reference
1. **Stage.** The host encodes the root pair as the memberless version 1 archive the receiver already reads, and sends it in pages: `Begin {length, SHA-256}`, `Page {offset, bytes}`, `Finish`. The receiver (`PagedDocumentArchiveIngress`) checks order, length, framing and digest, keeps the pages without a second copy and answers how far it got.
2. **Open.** A new command `LoadStagedDocumentArchive {seq, length, sha256, members}` replaces the bytes by the reference. The guest moves the verified pages into the place where the pages of an ordinary load command go today (`command_backing`), checks that length and digest are those staged, and continues **on the existing path**: same operation id, same polling, progress, cancel, acknowledgement, undo record, history head. Members stay in the command (at most 256 KiB each, as today).
3. **Choice.** `ArchiveTransfer.load` stages when the encoded command would pass 4 MiB, else it sends the command as today. Every browser caller passes there. Native: one function for kept, picked, hub and agent opens; the folder route keeps its own publish step and gets the same limits.
4. `Merge` stays at 8 MiB for now: it adds a read-back to an open document. It must refuse clearly instead of failing in the wire.

New: one action `Stage` (a `Begin` without folder identity), one command, one host driver per side. Everything else exists.

### Properties asked for
| | How |
| --- | --- |
| progress | bytes received (0 to 60 %), then the load's own count (to 100 %), as the native folder route shows it |
| cancel | `Cancel` before the open command retires the pages in steps; after it, today's cancel, which restores the previous document. Closing the instance does the same |
| bounded turns | one page per crossing. Page 64 KiB instead of 4 KiB (the size natural files use): 40 MiB is 640 crossings instead of 10,240. The receiver already takes a page in parts when its grant is smaller |
| digest, length | by the receiver before the open command is accepted; the command names both again |
| hostile input | nothing is reserved from the announced length; pages are paid as they arrive; one staged archive per instance; length above the limit is refused at `Begin`; a stage without a page for 30 s is retired; staging is refused when guest memory is above the 85 % line the cold pair already uses |
| undo, journal | untouched: staging changes no document state, and the load is the one of today |
| both hosts | the event and the reply exist in WIT and in both hosts; the browser needs the TS twin of the 40-byte request and reply codec |

### Limits, one constant each, derived
- `STAGED_ARCHIVE_MAXIMUM_BYTES` = `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` (80 MiB) for transport. The folder route's own 8 and 4 MiB go (g1-m11 has this as `feat-restore-bound`; we take theirs).
- **What may be SAVED follows what is proven to open.** The save guard (0b) and the import guard move from 8 to 32 MiB, and higher only after the measurement below.

### The quadratic check
`O/📡️spr/📜️history/🛬️decode/🗂️file/🦀️.rs`, phase 8: one step per earlier edit. Change: compare as many earlier ids per step as the copy grant pays for (about 2,000), work charged accordingly. 9 MiB: about 1 s instead of minutes, 32 MiB: about 15 s (G). A second change, a hash index of the ids, removes the square entirely; it costs memory accounting and comes only if the measurement demands it.

## 3. What comes next, in order
| Limit | Where | Effect | Work |
| --- | --- | --- | --- |
| no history head in browser saves | `children/…/instance-root:25` prints the unsealed form | every open replays all edits | medium; **needed for a tolerable open above about 8 MiB** |
| head check copies and scans the whole history in one step | `📄️docs/🦠️envelope/…/🪜️maintenance-ladder:69, 326` | page stops responding, no cancel | medium |
| the model itself decodes in one step | `📥️whole-pack.rs`, BIM declares no stepped receiver | same; matters for a large imported model, not for history | large |
| guest memory 512 MiB | links and grants; native fixed at 512 | 4 to 6 guest bytes per history byte (G) on top of 313 to 325 MB for the house (M): room for about 20 to 45 MiB of history | declare a larger quota for BIM on desktop |
| saving encodes and copies the whole archive after every published edit | `document_archive`, shell, folder write | grows with the document, blocks | large: append only what is new |
| hub: 64 MiB a pair, browser actor output 1 MiB, cold pair 16 MiB | hub and actor constants | hub documents stay below 16 MiB in the browser | with g1-m18, g1-m21 |
| 3D and inference of a large MODEL | mesh and inference caches | about five house models may fill 512 MiB (G), at under 1 MiB of model data | separate topic: stream by storey |

Judgement: **32 MiB** with this design plus the history head. **50 MB**: possible on desktops with more memory, stepped head check and incremental saving; not on phones. **100 MB**: not by larger limits. The document must shed old history (fold), or keep it outside the guest and load it on demand.

How soon a project gets there: about 500 bytes per edit (G), so 8 MiB is roughly 17,000 edits.

## 4. Laws of the patch
1. A document of 7, 9 and 40 MiB opens and equals the one opened by the plain command: model, undo and redo list, head, revision. 7 MiB runs through both routes and compares them. 40 MiB is a transport and decode law on the native host with its peak memory printed.
2. One flipped byte in page n, a page twice, a page missing, a wrong length, a wrong digest in the command, an open command without a stage: refused with a code and EN/DE text, the document shown before stays, its pages are retired.
3. Cancel after half of the pages and after half of the load; close of the instance in both.
4. Announced length 80 MiB with one page: guest memory grows by one page only. A second stage while one is open is refused. Silence retires the stage.
5. No crossing carries more than one page; no guest turn passes its fuel and time grant.
6. History with 20,000 edits: steps grow with the edits, not their square; a repeated id is still refused at the first, a middle and the last place.
7. Codec: one JSON fixture for Rust and TypeScript, with a Python reference.

**First measurement, before anything is raised:** open synthetic histories of 2,000, 10,000 and 20,000 edits, print time per phase and `memory.size`. These two numbers replace nearly all guesses above.

## 5. What we take from others and what we need
| From | What | Why |
| --- | --- | --- |
| g1-m11 (XLSX ticket 26/12/14) | `feat-restore-bound` as published code; agreement that this route is the only one. Their `design-history-fold.md` stays the answer for unlimited growth, single user first | they raised the folder limits in a stage that is not in live |
| g1-m18, g1-m21 | the hub path: cold pair onto the same page receiver, its 16 MiB, the actor's 1 MiB output, a history head in browser saves; a word that nobody works on a paged archive read | hub documents otherwise stop at 16 MiB |
| whoever owns `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` | live SAVES up to 80 MiB today and opens 8: until this lands, the save guard must stay at 8 | documents that no longer open |

## 6. Order
1. Quadratic check and the measuring law: small, useful alone, also for today's builds.
2. Stage and open by reference, browser and native, guard to 32 MiB.
3. History head in browser saves, stepped head check.
4. Reading out in pages (after the model of `SubmitMediaExport`), incremental saving.
Steps 1 and 2 are the patch proposed here. 3 decides whether 32 MiB is pleasant or only possible.

## Open questions for the reviewer
1. Is a new command right, or should `LoadDocumentArchive` accept an empty pair plus a reference? The new command keeps every old law of the old one and raises the channel version.
2. The threshold of 4 MiB: `select_document_archive_reopen_route` has it and no caller. Use it there, or stage always and drop the second path? Staging always is one path instead of two but costs small documents two more crossings.
3. 85 % memory line at `Begin` and at every page: enough, or a fixed factor of the announced length?

## 7. The 8 MiB reply limit (history copy and rescue, 2026-12-23; by reading)
One paging for all of these, please, not a second one.

- **Who is bound:** `ReadState {part: "historyFreeCopy"}` and `{part: "historyRescue"}` answer one document archive. Above 8,388,576 B (host answer ceiling less 32 B) they answer `{"tooLarge":{bytes,maximumBytes}}` (`history_free_copy_refusal`), and nothing is saved or opened. The check also runs in the guest before any paging.
- **Paging already exists in live for `ReadState`:** `offset`/`length`/`release` in the query, `protocol::ChunkedValue`, `protocol::CHUNKED_READ_BYTES` (`plugin-app-impl`, `read_state`). Both answers pass through it in live; the shell's `readSnapshotPack` sends no `offset`, so they are never paged. The frozen tree has no `ChunkedValue` in `read_state`.
- **Before using it for these two:** the held value is keyed by `part|at|warm|through` and the revision, not by `documentId` or `archive`, so an abandoned read could be continued by the next copy or rescue. Key it by the request, or release on every first page.
- **Way in, rescue only:** the saved archive travels as base64 inside one `ReadState` command, so about 6 MiB in. It needs the staged upload of section 2 (open by reference), not a larger command.
- **Way out, then in again:** the shell loads the rescued archive with the ordinary stepped load, so only the reply is bound, not the load.
- **Also unpaged:** Export Model to `importModel` passes the file text as one command argument (`history-copy-1223.md`, section 1).
- **Turn:** `parse_document_pack` and the member replays run in one guest turn without progress or cancel. Paging the reply does not fix that; it needs a job.
