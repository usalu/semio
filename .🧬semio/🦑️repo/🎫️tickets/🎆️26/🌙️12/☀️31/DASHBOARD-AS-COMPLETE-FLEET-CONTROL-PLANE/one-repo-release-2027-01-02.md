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
| **First: the clear no for a long-held call** (`lean-builds`) | A call that has waited 30 minutes, while the memory guard held new work back for most of that time, ends with status 69, says that nothing was started and, where the fleet can take the work, shows the command for that | of 78 such long waits 49 were `cargo`, which waits only in the native program (counted by `lean-builds`) | `a-long-held-call-is-told-no-with-the-next-native-stage`, ef77eb4ee11e…, 3 files; written upon live as it is (checked 10:24). Never compiled, never run. Packages: `semio-framework-capacity-run-admission` (two new tests) and `semio-framework-repo-capacity-command` |
| Blocker board in small files | A new entry writes its own small file instead of the Mac's whole file | 1,412 MB a day down to about 8 MB for each Mac (calculated, not measured) | Stage 045f07126b53…; types, its own tests and the rehearsal green; Rust libraries compiled, 37 of 37 tests green; 5 tests wait for the whole program; would-promote open |
| Line in the dashboard about held files | "The fleet settled N files, M are being joined"; only what truly needs the user stands at the top | 306 deletions are held on g1-server (1 January) | Reader for the record as designed so far compiles, 5 of 5 tests green (g1-m10, 2 January, 10:14); it must be rewritten for the new record of `change-sets`; daemon and view not written; needs build 71 and the design of `change-sets` for who settles |
| The gate that knows a state a little ahead (`lean-builds`) | A guard state written a moment after the gate looked no longer counts as "no guard", so no build slips past a hold | none measured; a correctness repair | `the-gate-knows-a-state-a-little-ahead-with-the-next-native-stage`, 7b2667404a45…, 6 files, 2 Rust; never compiled |
| The lent unit that can grow (`remote-exec`) | A lent build that needs more memory at its last step gets it instead of being refused every time | of 172 jobs 15 ended for memory, 18 % of all seconds (measured); the upper limit of the saving | `a-lent-unit-can-grow-natively-stage`, 433e7ca30268…, 12 files, one line in Cargo.lock. Final. Its four libraries compile (g1-m10, 2 January). Library tests with and without the stage: the same 25 red both times (most refused by the sandbox, so not run; four old failures), its own two green. Not run: its TypeScript test, the whole `repo`, a real job that grows |
| The tool list after a late first start (`lean-builds`) | When an app's first tool list ran out of time, the app is told as soon as the tools are there; progress and error carry the last line of the waiting server | none given | `the-tool-list-follows-a-late-first-start-with-the-next-native-stage`, 04b9b54a0061…, 5 files, all in `🔌️mcp/🛡️front`; written upon live as it is (checked 09:30). Never compiled, never run. The release run compiles `semio-framework-repo-mcp-front` (standard library only) and runs its tests, with one new case in `🔁️session-across-restart` |

## Built together

Nothing yet. No part shares a file with another part or with the builds 70 and 71 (file lists compared 2 January, the tool list at 09:30, the clear no at 10:24). Whether they fit together is shown only by a build.

- **Whole build on a worker:** works. g1-m17, 31 December: 1,307 s, 4,096 MB booked, exit 0, nothing published or installed. Next place: g1-m10 in the evening, when it can grant 4,096 MB; `remote-exec` wants 20 GiB of free disk at the start.
- **The five waiting board tests are TypeScript** and call the finished program. A carried job cannot run them. So the program has to come back (`remote-exec` tries that tonight with a tiny program), or it is built on the hub, as `change-sets` did with build 70 on 2 January, 00:58.

## Order of arrival with old programs

- **Board:** step 1 (4 files) changes nothing for an old program. Step 2 (19 files) lands only with the new `repo` and the move of the entries. Until a Mac has the new program, its `repo blocker` refuses loudly and shows no empty board. Before that, the unsent entries of ten Macs must be settled, see below.
- **Held files:** on a Mac whose sync does not write the list yet, the line would say "unknown". So that sync version comes first.
- **Gate:** program and files in either order (read, not tried). First `the-memory-guard-gets-its-lost-handover-back-stage`, because every guard hands over once when the files arrive.
- **Clear no:** the program cannot even be compiled before `a-long-held-call-is-told-no-stage` (f66cabf7e075…, 6 files) is live, because it takes that stage's schema and cases into itself; at 10:24 that stage was not live. After that, an old program waits as today; a new one without the file `lasting-hold` too (by design).
- **Tool list:** order of program and files not looked at yet.
- **Lent unit:** in either order; no record and no file format changes (read, not tried). Only a Mac with the new program gains.

## Needed for any build, whichever parts go in

- Live does not declare the command `cache disk` in `build-surface.json`; without it a native `repo` did not compile on 31 December. Still missing at 01:46. Mend: `cache-disk-is-declared-stage`, 2 files.
- The root `Cargo.lock` of live lacks five lines of other crates; a build with `--locked` stops there. `fast-landings` and `live-is-whole` know.
- `replica release-set` has no row in live's `root.json` (checked 01:46); that stopped a program at its start. In the builds 70 and 71 the row is there and both programs start; on live it is still missing.
- `repo` and the sync are one file, so this is a sync release too (see the top).

## Proposals beyond the six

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
2. `a-long-held-call-is-told-no-stage` lands (`lean-builds`, `fast-landings`); the rest of the held-files line (dashboard session).
3. Compile and test the clear no first, then the gate, the tool list and the held-files reader for the new record on a worker; the TypeScript test of the lent unit and one real job that grows.
4. Lay all parts on build 71, build once as a whole, run the five board tests on that program.
5. Settle the unsent board entries.
6. Name the day.

## What the user should know before saying yes

- `repo` and the sync program are one file. Once one Mac runs the new file, its published record approves itself after 30 minutes and every machine takes it. So there is no trial on one Mac without deciding this first.
- The way back of the board is three things in one move: the former texts, the entries back into single files, the former `repo`.

## Added 2 January, 11:34, by `fast-landings`, by word of the coordinating session

**The release can be parted, decided 11:33: first a small one for the command line alone.** The sync stays as it is. Why and how, with the trial that has to prove it: `repo-release-for-the-command-line-alone-2027-01-02.md` in the ticket FAST-LANDINGS-AND-TESTS. The sentence at the top, "a `repo` release is a sync release", holds for a publication to `v1/native`; it does not hold for one that only writes the green receipt.

Also waiting for a new `repo`:

| Part | What it brings | A number | State |
|---|---|---|---|
| **`cargo` starts small and grows** | The installed program of December books a fixed amount; today's rule starts at 1,664 or 2,112 MB and grows when needed | books 3,584 MB for a usual peak of 767 MB; 92 of 118 calls that waited are of this kind (`lean-builds`) | In live's source already, so it comes with any build from live. First in the small release |
| The clear no, for `cargo` itself | see the first row above; `cargo` waits only in the native program, so the TypeScript half alone does not reach it | 49 of 78 long waits were `cargo` | as above |
| The tool server's late first start | see "The tool list after a late first start" above | none | as above |
| Measured peaks | each `cargo` run tells its measured peak for the job, not only what was booked; the proof of a compile (`compile-proofs.jsonl`) and a fairer booking need it | `peakMegabytes` is empty in every record today (`remote-exec`, 10:26) | not written |
