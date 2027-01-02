# The content of a later release of `repo`, with everything that waits for it (2 January 2027, 02:10)

By `lean-builds`, `remote-exec`, `change-sets`, `fast-landings` and the dashboard session, by word of the coordinating session. Nothing here is landed, published or installed. Full list with all details: `native-release-list.md` in the ticket RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE.

## The point that decides everything: a `repo` release is a sync release

`repo` and the sync are one program file. All Macs run a program of 21 December; the sync source on live has moved on since, and nobody has tried it. So the parts below cannot go out "without touching the sync" when built from live. A release switches every Mac within minutes.

**Decided by the coordinating session, 2 January:** this page is the content of a LATER release. All parts stand on top of the new sync version, built and tested as a whole. Its day comes after g1-m14 and g1-m01 have run clean, with the user's yes. Nothing is sealed or published before. Building the parts upon the program of 21 December is not pursued.

The joined build of `change-sets`, on which the release stands:

- `second-build-joined-70-stage`, ea1a9269b216…, 45 files, for g1-m14: suite 329 of 329, whole program built 2 January 00:58, tried on the hub only; the memory trial is missing.
- `second-build-joined-71-stage`, c26411eb6a52…, 68 files, for g1-m01 and after: 376 of 376; whole program not built yet. It alone writes `waiting.json` and `joined.json`.
- What it brings: in 87 real cases of 1 January the program of today left out somebody's lines in 46, the new one in none.
- Both are written upon a text in which 23 of 227 source files of the sync differ from live.

## What goes in

| Part | What it brings | A number | State |
|---|---|---|---|
| Blocker board in small files | A new entry writes its own small file instead of the Mac's whole file | 1,412 MB a day down to about 8 MB for each Mac (calculated, not measured) | Stage 045f07126b53…; types, its own tests and the rehearsal green; Rust libraries compiled, 37 of 37 tests green; 5 tests wait for the whole program; would-promote open |
| Line in the dashboard about held files | "The fleet settled N files, M are being joined"; only what truly needs the user stands at the top | 306 deletions are held on g1-server (1 January) | Reader written, never compiled (planned today from 9:00); daemon and view not written; needs build 71 and the design of `change-sets` for who settles |
| The gate that knows a state a little ahead (`lean-builds`) | A guard state written a moment after the gate looked no longer counts as "no guard", so no build slips past a hold | none measured; a correctness repair | `the-gate-knows-a-state-a-little-ahead-with-the-next-native-stage`, 7b2667404a45…, 6 files, 2 Rust; never compiled |
| The clear no for `repo cargo` (`lean-builds`) | On a Mac on hold for a long time the call says at once "not started" and names a Mac with room | of 78 such long waits 3 were seen to get room, 71 left without (measured, provisional until about 16:40) | **No source yet**, only an accepted design |
| The lent unit that can grow (`remote-exec`) | A lent build that needs more memory at its last step gets it instead of being refused every time | of 172 jobs 15 ended for memory, 18 % of all seconds (measured); the upper limit of the saving | `a-lent-unit-can-grow-natively-stage`, 433e7ca30268…, 12 files, one line in Cargo.lock. Four libraries compiled on 1 January with an older sum; Rust tests and TypeScript test still waiting; never shown with a real growing job |

## Built together

Nothing yet. No part shares a file with another part or with the builds 70 and 71 (file lists compared 2 January). Whether they fit together is shown only by a build.

- **Whole build on a worker:** works. g1-m17, 31 December: 1,307 s, 4,096 MB booked, exit 0, nothing published or installed. Next place: g1-m10 in the evening, when it can grant 4,096 MB.
- **The five waiting board tests are TypeScript** and call the finished program. A carried job cannot run them. So the program has to come back (`remote-exec` tries that tonight with a tiny program), or it is built on the hub, as `change-sets` did with build 70 on 2 January, 00:58.

## Order of arrival with old programs

- **Board:** step 1 (4 files) changes nothing for an old program. Step 2 (19 files) lands only with the new `repo` and the move of the entries. Until a Mac has the new program, its `repo blocker` refuses loudly and shows no empty board. Before that, the unsent entries of ten Macs must be settled, see below.
- **Held files:** on a Mac whose sync does not write the list yet, the line would say "unknown". So that sync version comes first.
- **Gate:** program and files in either order (read, not tried). First `the-memory-guard-gets-its-lost-handover-back-stage`, because every guard hands over once when the files arrive.
- **Clear no:** an old program waits as today; a new one without the file `lasting-hold` too (by design).
- **Lent unit:** in either order; no record and no file format changes (read, not tried). Only a Mac with the new program gains.

## Needed for any build, whichever parts go in

- Live does not declare the command `cache disk` in `build-surface.json`; without it a native `repo` did not compile on 31 December. Still missing at 01:46. Mend: `cache-disk-is-declared-stage`, 2 files.
- `replica release-set` has no row in live's `root.json` (checked 01:46); that stopped a program at its start. In the builds 70 and 71 the row is there and both programs start; on live it is still missing.
- `repo` and the sync are one file, so this is a sync release too (see the top).

## Proposals beyond the five

- `the-native-light-lane-lets-old-grants-go-stage` (`lean-builds`, 4 files): small requests no longer wait behind old services. Not compiled, no number.
- To leave out, by `lean-builds`: the two lane repairs. They delete files; five tests were red beside the first, the second was never compiled.

## Board entries that never reached the others (`fast-landings`, 2 January)

Page: `before-a-switched-off-mac-comes-back.md`, section "Blocker board". No day for the move is named before these rows are done, or before the coordinating session says it may go without them.

| Mac | Known |
|---|---|
| g1-m22 | 92 lines missing on live; the hub has a copy of 1 January, 18:11 |
| g1-m02, m06, m08 | the file has grown past the size that may be read; not fetched yet; may be read since the word of 2 January, 01:55 |
| g1-m03, m11, m12, m17, m20 | not known, too large on both sides to compare |
| g1-m05 | does not answer; live has no board file of it |

## What is missing, in this order

1. g1-m14 and then g1-m01 run clean with the new sync (`change-sets`).
2. The source for the clear no (`lean-builds`) and the rest of the held-files line (dashboard session).
3. Compile and test the gate, the lent unit and the held-files reader on a worker.
4. Lay all parts on build 71, build once as a whole, run the five board tests on that program.
5. Settle the unsent board entries.
6. Name the day.

## What the user should know before saying yes

- `repo` and the sync program are one file. Once one Mac runs the new file, its published record approves itself after 30 minutes and every machine takes it. So there is no trial on one Mac without deciding this first.
- The way back of the board is three things in one move: the former texts, the entries back into single files, the former `repo`.
