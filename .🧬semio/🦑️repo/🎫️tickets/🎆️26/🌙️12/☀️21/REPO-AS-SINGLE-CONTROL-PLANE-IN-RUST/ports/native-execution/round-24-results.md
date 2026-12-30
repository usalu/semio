# Round 24 and 25 (23 Dec): unknown names, import following, file lists stored once, first trial seal

Order: `22-unknown-projects.patch`, `23-two-checkouts.patch`, `24-imports-and-file-lists.patch`. Order list and checksum table: `🗑️generated/round-24/` in the ticket folder. macOS only.

## State of patch 24

- Compiled and tested in round 24: import following and file lists (466 library tests of five crates passed, 0 failed, 12 ignored).
- **Changed since and not compiled:** everything under "Changed after the trial seal". The patch must not go live before the next round.
- Goes live only together with a newly installed `repo`: the installed one cannot read the new form of the file lists.

## Trial seal of the tree copy (debug build, own scratch folder)

No seal was finished. Size, reading time and the test drivers of the 558 targets are therefore still not measured.

| Run | Ended by | After | Highest resident memory |
| --- | --- | --- | --- |
| 1 | free disk below 12.5 GiB | 413 s | 1.05 GB |
| 2 | my own time limit, only to take a sample | 165 s | 1.1 GB |
| 3 | free disk below 12.5 GiB | under 1 s | - |
| 4 | free disk below 12.5 GiB | 168 s | 1.2 GB |
| 5 | the agreed 3 GB limit, while the documents were built | 757 s (12 s of it paused) | 3.1 GB |

What used the disk is not known. During run 5 the seal had no temporary file open and free disk was mostly steady. Since run 5 the guard pauses the seal instead of ending it.

What run 5 left behind:

- `generated-dependencies.inexact.json`: 202.5 MB, 1,170,228 lines on 20,347 targets. The copy has no `node_modules`, so part of the "unresolved" lines comes from the copy.
- 22,052 source lists, 86.8 MB; 5,499 lock contracts, 1.1 MB.
- No graph document.

## Changed after the trial seal

- **Time:** in a 3 s sample at 13 minutes, about 88 % was spent walking imports, again for every target. Each entry module is now walked once, and the direct dependencies of a crate are read once.
- **Memory, by reading, not measured per part:** every project was held with its file lists spelled out, and once more in its own document. Projects now refer to a list by digest; only the assembly spells it out, one project at a time.
- **`query.json`** held every project in full, while its only reader uses the names. It now holds the names.
- **The note of inexact targets** now counts each reason once (`wider`) and names only targets that lost their cache claim (`uncached`). `ports/graph-without-nx/compare-producers.py` still reads the old form and was not changed.
- **Progress and cancellation:** this phase had neither. It now reports the project count in both languages and stops when cancelled.
- New tests: modules that import each other; a row from references equals a row with the files spelled out.

## Open

- Compile and run again, including `targets` and `inference-vectors` of `repo-graph-producer`, which my rounds never built.
- `show project` has no "before" on the native route unless the old form turns out to fit the 134 MB limit.
- One earlier size estimate came from a script that the automatic check had refused and that an agent then ran another way. That was a breach of the rules; its figures (53 to 65 MB stored) are provisional and must not be relied on.
- "semio steps aside" only while profiling: next round, after `first-look.patch` is live.

## Prepared for the next round

- `trial-seal.sh`: runs the trial seal alone and keeps time and memory peak per phase, so that a stop names its phase. Tried with a stand-in program.
- The next build optimises the graph crates (level 1); `repo-cli` itself, the hash and the JSON crates stay unoptimised, so its times are still upper bounds.
- `count-drivers.py`: test drivers among the inputs, stored and written-out size. Tried on one small made-up assembly.
- `compare-graphs.py` now also takes two sealed generations, and starts with a table of projects, targets, inputs and cache claims (same, native more, native less or not provable). Its 26 planted cases give the same result from both forms.
  - Made-up graph of 5,500 projects, 22,000 targets and 6,000 lists with few differing lists: 66 s, 649 MB. Same differences as before the speed-up (354 s).
  - The same graph with every list differing: not finished within 280 s, 775 MB.
  - Never run on real seals.
  - It did not know the compact `{closureOf, tests}` project lists of a sealed file until 23 Dec, evening; it expands them now and a case holds that.
- `check-against-sources.py`: holds a native seal against the project files themselves. All project names and folders; for 30 projects declared targets, commands, outputs, target dependencies, edges and the files that `build`, `check`, `test` and the scripts read. With `--compiled=<cargo target folder>` also the files rustc recorded for every compiled crate. 12 planted cases hold; never run on a real seal.
  - It does not say whether a target lists more than it needs. Extra targets and extra edges are listed to be read, not counted as faults. Targets that never replay are only counted.
  - It needs Python 3.11 or newer (`tomllib`); run it with the complete test Python.

## Rounds 26 and 27 (23 Dec, evening)

- Round 26: all of patch 24 compiled (568 crates, 7 minutes, graph crates at level 1). 397 tests of five programs pass, 0 failed, 9 ignored: producer 30 + `targets` 9 + `inference-vectors` 3, graph inputs 24, repo-cli 331. Among them `declaredTestReachingCargo` and, with patch 25, the recorded handshake (90 names, no `nextCursor`).
- Trial seal 6: **refused, 214,156,504 bytes against 134,217,728.** 691 s, of it assembling 659 s, disturbed by other tests (312 s CPU). Peak resident: start 231, discover 525, read 615, scan 648, assemble 1808, documents 2026 MiB; footprint 2.9 GB.
- The note file is 0.1 MB (was 202 MB).
- From the 22,054 saved contracts, by the rule of the schema: distinct lists are about 42 MB. So the project rows and the end row hold about 170 MB. What fills them is not measured.
- Round 27 was to measure that, with the limit raised in the copy only. The build ended with signal 15 from outside while it was paused for low disk; sender unknown. **The raised limit is still in three schema files of the copy and must go back before the next cut.**
