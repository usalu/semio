# Coordination, 27 December 2026 (from 12:26 CET)

Deadline: runnable proof in `/Users/ueli/Documents/programming.semio-tech.com` by 17:00 CET. The owner commits and pushes.

## Route

The proof uses the prototype route in [poc-shortest-path.md](poc-shortest-path.md): component driver, `dev browser-build architect prototype`, then packing and installation. It replaces the `build-standalone:release` route for the proof. No step of it had completed when this note was written.

A plain `repo cargo build` of the component reached 127 units without a compile error and was stopped: the driver compiles with its own profile and does not read that output.

## Site declaration

The Architect dev variant declared no `site`, so the distribution would not have used static mode or gzipped cores (`🚚️distribution/📜️script.ts`, `distributionStaticSiteV1`). It now declares one with browser storage, the three engines and the `demo` example. Test: `✏️s/🧑‍💻dev/🎭️variants/🏛️architect/🧪️tests/🌐️site/🟦️.ts`, 2 passed.

Forms names a `🌐️site/🔣️.json` that is missing on disk. Not changed here; it belongs to the Forms work.

## Feature work

Prepared outside the live tree until the proof component has compiled, so the compile reads stable sources:

1. Space operations: delete from the row, duplicate, reorder, type, group, live totals, target against designed area.
2. Areas window: treemap, area bubbles, target against designed bars.
3. Graph layout by relationship, jump from a finding to its entity, explicit adjacency kind, bounded Checks result.

None of this has been compiled yet.

## Progress at 13:18 CET

- `dev browser-describe` now takes the requested build mode (release stays the default), so the prototype component driver runs without project graph planning. Its three route tests pass. The prototype component run started at 12:49 on source snapshot `8c883e502b07`; 590 units compiled so far, no errors, not finished.
- The browser entry did not link: 25 missing exports or files. This Mac held older copies than the server and most peers. 52 files were aligned with the version at least two of three peers agreed on and that was newer than the local copy. Files that were newer here (44) were kept.
- Eight new map files were still on their way from g1-m07 and were fetched from there.
- `🌎️hub-source/👷️capability` was a stand-in written on 27 December in this ticket; the original from the server replaces it.
- Two defects fixed: `📁️folder/✍️write` imported `equalByteArrays` from a module that does not export it, and `ui-contract` did not export five colour modules. `World3dHost` combined new terrain work with an old picture hook; the current picture component is wired in and the terrain work kept.
- Result: 2,363 modules, 0 problems (`link-architect-entry.ts`).

Tools: `peer-candidates.py` lists files that differ from a peer, `peer-align.py` aligns them (dry run without `--go`), `peer-versions.py` compares named files, `link-problems.sh` prints what is still broken.

Not aligned: 14 build and compiler files, because a running build uses them.

## State at 15:31 CET

No site is installed. The Pages checkout holds `CNAME` and `README.md` only.

### Why the live tree cannot build Architect today

- Snapshot `8c883e502b07` (12:55): module file `work-demand.rs` had not arrived.
- Snapshot `a72f0bd7aee5` (14:11): module closure complete, then refused because `semio-s-artifact-architect-program-inferences` exceeds the 262,144-byte source limit of a crate (measured 315,483, upper bound).
- `semio-s-artifact-stdio-xlsx-base` measured 737,648 bytes in the same snapshot. Its rework on g1-m11 is unfinished. The limit was not raised.

### Proof route

- Component: compiled from capture `e7ff084231ca` of the Procedural session (app channel 27). Its Architect sources are older than live: 246 differences. The descriptor tool is built; the component pass has just started.
- Site: `poc-host-scripts/build.sh`, described in `proof-host.md`. It does not use the regular builder or its engine receipt check. Engines come from the build of capture `f58975f9e9af`. Tested with the procedural module only.
- The component run writes its descriptor pair into the live tree. The previous pair is kept in the session scratchpad (`descriptor-live`) and must be put back, because channel 27 does not belong in the live tree.

### Prepared, not landed, not compiled

1. Space operations, Areas window, graph layout, checks and adjacency changes: 56 files.
2. Split of the two oversized crates into eight, largest 184,402 bytes.

Order: land the features, land the split, compile, then test in the browser.

### Tool changes made today

- `repo dev browser-describe` takes the build mode and `--snapshot-root=<path>`; 5 tests pass.
- `component-rust-files.py` lists missing Rust modules of a component before a build. It reports test-only and `🌿️vcs` paths that are not real gaps.

## State at 18:45 CET

The 17:00 deadline was missed. No site is installed; `/Users/ueli/Documents/programming.semio-tech.com` is unchanged.

### Reached

- First complete compile and link of the Architect component (capture `3e6f931ef89e` = `e7ff084231ca` plus one Architect file, app channel 27): core 340 MB, 53 MB compressed.
- First site bundle with Architect: 99 MB, 172 files, content check 0 findings. Output `🗑️generated/poc-host/site`.
- First start in a browser: shell, menus, modes and the four windows appear.

### Why it is not installed

The guest dies on its first action, opening the example, in every start: `Window owner must declare its original disposer birth`. The windows stay empty and nothing can be edited.

### Architect defects found by compiling and running it for the first time

1. `ProgramSnapshot` had no `ArtifactNativeSnapshot`. Fixed in the live tree; compiled in the capture.
2. The four window config owners do not implement `store_disposer_birth`. Being fixed, together with other hooks whose defaults refuse at run time (see `architect-runtime-contracts.md` when finished).
3. The inferences crate exceeds the source limit in the live tree. Split prepared, not landed.

### Mistakes of this session

- `peer-align.py` replaced files by date and majority. It overwrote local work in `🧬️descriptor-pair/🟦️.ts` (restored at 18:27, 25 tests pass). An audit of all replaced files is running: `alignment-audit.md`. Do not use `peer-align.py --go` without comparing contents.
- The restart at 16:43 waited about six minutes for image space that could have been freed first.

### Next build round

Seal a capture with all runtime fixes, compile, bundle with `poc-host-scripts/build.sh`, test in the browser, install only if the editor works. A round takes over an hour; the last link alone took 32 minutes. The Procedural session builds first.

## State at 20:35 CET

- Round 2 (capture `8ae74f465f62`) is ready but not started. It was refused once at 20:24 for space (8,269 of 8,679 MiB). It starts by hand when the Procedural session reports that its lane is out of the compiler image.
- This Mac has published nothing to the fleet since 24 December 10:04: `.cache/f/boot/rebaseline.json` keeps the replica receive-only (blocker `g1-m02-469`). Fleet checks of the live Architect workspace therefore compile older code and prove nothing about the new features. Checks have to run on this Mac.
- The marker was left alone. About 3,200 held-back files could overwrite newer work on other machines.
- Backup of the live Architect plugin and of all files changed today: `~/semio-alignment-backup-2026-12-27/live-2030/live.tgz` (6,023 files).
- The new features and the crate split are still not compiled.

## State at 23:35 CET

- Round 2 compiled, linked and packaged (23:03). In the browser: demo content in the windows, adding a space, undo, redo and the reports work.
- Saving failed. Cause: `🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio` had `create-register-row` inside a comment line, so a document with an added entry could not be encoded. Repaired live, with a test that compares the table with the text grammar (not run yet). On a diagnosis-only copy with that one byte changed, saving and reload work. That copy is never installed.
- Shell of the proof: patches 26-30, 40-43, 45-49 and 51-54 of the Procedural ticket added; own `shell-patches/01-graph-serial-attach.patch` for the blank or light graph.
- Known limits of the older Architect: delete and rename in the register list do nothing; the Catalogue is English only; registers and reports need their window active first. The last one is fixed live (`target` in the register and report window configuration), not compiled.
- Next: round 3 from capture `e054220a673b` (only the repaired table) when the Procedural session frees the compiler. An agent prepares list editing for the round after it (`release-list-editing.md`).
- The live version still cannot be packaged: `semio-s-artifact-stdio-xlsx-base` has 799,521 bytes and `…-base-calculation` 349,000, the limit is 262,144.

## State at 23:55 CET

- Round 3 now uses capture `205b07b81843`: `e054220a673b` (repaired operation table) plus register list editing (`release-list-editing.md`). An independent review found no compile error and recommends the build. Nothing was compiled. Fallback if it fails: `e054220a673b`.
- Shell: patch 56 of the Procedural ticket added. `shell-patches/01-graph-serial-attach.patch` replaces a trapped graph session and sends the theme after each scene; its test is beside it. Engine crash: blocker `g1-m02-471`.
- Start: when the Procedural session reports that its lane is out of the compiler image. Command: `round.sh <capture> <log folder>`.
