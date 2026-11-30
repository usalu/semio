ready to land (rev 3): /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H332/stage (16 files: 9 changed on fresh live bases, 7 new; gate check pending (train); no dependency on another stage; `landBaseProblemsV1` empty)

# Result H332 (F2): frozen snapshots for long builds and gates

## 1. Today's mechanisms (found, not assumed)
| Layer | What it does | Where it falls short |
|---|---|---|
| Churn protocol `📁️filesystem/🧾️observation/🔁️churn` | A read that sees a file move raises `ConcurrentEditErrorV1`; layers read, snapshot, build retry with back-off; an escaped edit ends the outermost command with the restart exit code and the front door starts the WHOLE command again (up to 6, text "Another process kept editing <path> ... then starting the command again (k of 6)"). | The unit of restart is the command. The path in the message is the label of a closure, not the moved file (H61). |
| Native cargo (`native-build/📥️source/👁️drift`, `📎️retained`) | Admitted sources are watched while rustc runs; an edit whose exact body the witness holds is deferred and proven afterwards by rustc's consumed-byte checksums, otherwise the cargo tree is cancelled and a build-layer concurrent edit raised. | Already used-file granular for cargo units. Nothing equivalent for gates, typecheck, tests, nx tool stage. |
| `📸️snapshot` (H95/H114/H124, LIVE) | Persistent journal-advanced base per machine, generation-pinned lane root (APFS clone / reflink via COPYFILE_FICLONE, copy elsewhere), digest = SHA-256 over sorted `path NUL content-hash`; `root` mode runs the command in a child whose checkout is the lane root and whose entry is the snapshot's copy of the tool: no restart possible. | (a) default was `digest` for every command: builds still ran on the live tree unless someone set SEMIO_SOURCE_SNAPSHOT_MODE=on. (b) A lock file the child rewrites (Cargo.lock, bun.lock) stayed in the lane and never reached the live tree: proven on live, see below. (c) No notion of "used" inputs: nothing says whether a frozen result still holds for the live tree. (d) No counter of voids. |
| `🏗️build/📸️checkout-snapshot` (LIVE) | Immutable content-addressed generation (read-only, holders, retention), designed for hour-long release builds. | Used only by os-plugin `driver-stages`; `run`/`run-many` do not use it. |
| `repo land` | Overlay = CoW clone of live + staged writes, gates run on the overlay (frozen), `landBaseProblemsV1` + `--rebase` at apply; `🔁️recheck` re-runs only gates whose declared inputs changed. | Frozen already; the open point is only how the overlay is cloned (not one instant) which the 📸️snapshot cut (rounds until consistent) solves; not changed here. |
| H94 sealed tool snapshot (STAGED, H293/stage-H94) | Content-addressed tool closure for sidecar roles, MCP, land; gated promotion. | Not landed; roles still restart for any closure edit. Complements this stage (this one pins the CLI command's entry per run). |

## 2. Measurements (honest: no counter existed)
- Edit rate of code in `🧰️framework` + `✏️s` (find -mmin, 01:50 11/30): 8 files / 5 min, 36 / 30 min, 281 / 2 h, 796 / 6 h, 3146 / 24 h (about one file every 27 s on average; quiet at night, 0 in the last ten minutes at 01:34). A 12 min command sees about 14 edits, a 60 min build about 70.
- H61 (result-H61.md): a 12-13 min command restarted 3 of 3 times on the same moved closure (authorizer closure 2084 files); 45 of 56 min were restarts. Fixed by an in-command build-layer retry (H61, landed 10:01), not by freezing.
- Scratch logs (877 files in SP, 4 levels): 7 hits of the restart/drift texts (H61 3, H35, H37, H56, nd5/f3 logs one each); coordination.md has no such line. The restart texts are not logged centrally, so the real void rate cannot be reconstructed. The new ledger (`voids.jsonl`) is the fix for that.
- Landing refusals in coordination.md (749 lines, 11/26-11/30): 12 REFUSED, 14 rebase conflicts, 9 stale bases, 76 RED, 85 LANDED, 15 capacity-grant timeouts (infra, not edits). Stale bases/rebase conflicts are the landing analogue of a void and are already handled by `--rebase` and the batch rebase; they were not changed.
- Live defect proven (livecheck/live-baseline.test.ts, runs the LIVE `snapshotRunV1`): the child rewrites `Cargo.lock` in the snapshot; afterwards the live `Cargo.lock` still holds the old content (test fails on live: expected "# v2", received "# v1") and the lane keeps the child's copy while its digest claims the old one.

## 3. Design (what the stage implements)
One mechanism, no fifth snapshot: the per-command root mode of `📸️snapshot` becomes the default for `cargo`, `test-file`, `typecheck`, `test`, and gains the missing semantics. The immutable checkout-snapshot stays the substrate for hour-long `run` builds (follow-up below).
1. **Frozen by default** (policy `defaultMode: "on"`, schema-checked). Unset `SEMIO_SOURCE_SNAPSHOT_MODE`: root-mode commands run frozen and build the persistent base once if missing (notice in en/de); `run`/`run-many` keep digest; `off` and `digest` unchanged. One value reverts it.
2. **Own writes are not outside edits** (`🧊️frozen`: `snapshotFreezeOwnV1` before start from the manifests, no tree walk; `snapshotAdoptOwnV1` after exit). Policy `ownWrites.names` = Cargo.lock, bun.lock. Decision table (language-agnostic fixture, Python oracle): keep / adopt (live still holds the frozen content: atomic hidden-file + rename into the live tree) / same / conflict (a peer changed it: live stays, the command's version is dropped) / removed (deletions never propagate). The snapshot copy is always put back to the frozen content, so it still equals its digest.
3. **Void only when a used file changed**: the child records files it used in the JSON file named by `SEMIO_SOURCE_SNAPSHOT_USED` (`snapshotRecordUsedV1`, merge + sorted, schema `Used`); `snapshotJudgeV1` hashes them in the snapshot and live: `valid`, `void` (names the changed files), `unknown` (nothing recorded: no evidence, no claim). A file the command wrote back itself counts as unchanged only while the live hash is the one it wrote. Edits to unused files never appear.
4. **Tool code pinned by hash**: the child runs the snapshot's copy of the entry; receipt gains `tool {entry, sha256, runtime}` (notice en/de, also in the receipt file the child reads).
5. **Ledger** `<base>/voids.jsonl` (schema `LedgerRow`; keep 2000 rows): command, digest, tool hash, verdict, used/changed counts and first three paths, adopted, conflicts, seconds; `snapshotLedgerSummaryV1` for `repo doctor`/fleet status later. This makes the void rate measurable.
6. Cross-platform: node built-ins only; COPYFILE_FICLONE (APFS clone, Linux reflink, silent copy fallback incl. Windows); atomic rename; UTF-8 byte order for sorting; max stage path 103 UTF-16 units.

## 4. Proof
Where: coordinator, one process at a time, nice 10, load 31-44, on a proof overlay (live tree symlinked, the snapshot module copied with the staged files on top; MY/H332/mkproof.py). NOT the production worker port, NOT `repo land check`.
- New tests `📸️snapshot/🧊️frozen/🧪️tests/🟦️.ts`: 9/9 (decision + verdict tables = Python oracle = declared expectations (the oracle caught an `undefined`-vs-`null` slip in my first TS version); schema of Used/LedgerRow; due-mode table; used record; ledger; lock write back with peer edits of unused file (valid), of used file (void, de/en), of the lock itself (conflict, live kept); tool pin = independent SHA-256 and the child's entry path is inside the snapshot while the live entry is edited).
- Existing snapshot suites with the staged files: `🧪️tests` (18, one test updated for the new default), `⏩️advance` (13), `🔑️unit-key`: 44/44 together before the last test-only typing fix; final run 27/27 (frozen + snapshot tests), both also with SEMIO_LANGUAGE=de in the shell for the frozen file (9/9).
- Typecheck: `tsc -p` on a project that includes the staged snapshot files with their import closure: 0 errors in `📸️snapshot`; 6 errors elsewhere (host-capacity warden TS2367, native-build ceiling TS2322, invocation plan TS2353) are live baseline, not touched.
- Stage format: `readLandStageV1` valid, `landChangesetV1` 9 entries, `landBaseProblemsV1` empty.
- Test fails on live, passes on stage: livecheck/live-baseline.test.ts (live) vs the lock write-back test (stage).
- Never ran: production `repo test-file` / worker gate, `repo land check`, Windows, a real `repo cargo` inside a frozen run with a rewritten Cargo.lock, a Linux reflink.

## 5. Open items / risks (decision for the train)
- The default flip affects every machine at once: the first root-mode command per machine builds the base (60-127 s under load, clones share blocks, ~330 MB measured for 8.5 GB logical). Revert = `defaultMode: "digest"`. Land when a worker can run the touched tests.
- Producers of the used list are not wired: cargo (dep-info of the finished units), typecheck (tsc listFiles), test-file (import closure), land gates (`landSnapshotV1.inputs`) should call `snapshotRecordUsedV1`; until then verdicts are `unknown` and only own-write adoption, tool pin and ledger are active.
- `run`/`run-many` (the hour-long Nx builds) still use the live tree: the workspace Source binding refuses another root (H89). Follow-up: take `captureCheckoutSnapshotV1` in the front door for `run`, `checkoutSnapshotEnvironmentV1` already declares the environment.
- bun.lock adoption covers the file only; a `bun install` inside the snapshot still changes the node_modules binding of the overlay, not the live generation.
- Tool pin covers the CLI entry of one command; sidecar roles are H293/stage-H94 (not landed).
- "Two-crate changes land together" (F2 tail): not touched; `repo land batch` already lands several stages atomically.


# Rev 2 (02:10, coordinator's three asks)

## What changed in the stage
1. **Used files for every frozen command; the verdict "unknown" is gone** (schema `Verdict` is now valid|void).
   - cargo: native-build collects the sources of rustc's dep-info claims (every unit of the run, fresh ones included) and records them through the new low-level module `process/🏗️build/📋️used-record` (`recordUsedAbsoluteV1`; drops paths outside the checkout and below node_modules, target, .cache, .git). Only active when the run retains consumed sources (the claims exist only then).
   - typecheck: `runTypecheckV1` records the planned files; inside a frozen command `typecheckCompileV1` adds `--listFiles`, records the compiler's file list and removes it from the output (`typecheckSplitFileListV1`). A fleet-run compile returns no list; the planned files remain.
   - test-file and test: before the child starts, `📸️snapshot/🧊️frozen/📋️used` records every selected test file with its resolved import closure, member directory and fixtures (the inputs of the verdict reuse key, bare imports through the land resolver).
   - everything else (and any command that recorded nothing): judged over the WHOLE closure, every file whose live identity differs from the cut counts as changed (a lock file the command wrote back excepted).
   - land gates: not changed. `repo land` is outside the snapshot policy and its `🔁️recheck` already re-runs a gate only when a declared input of that gate changed (per gate key); that is the same rule, so nothing to add.
2. **run and run-many**: judged, NOT isolated. They keep the live root: the land gate classifies "Exact Original workspace required", "exact managed workspace Source binding required" etc. (`workspaceBound`, land policy) as failures any non-live root causes, so a frozen root for `run` needs the storage laws (♻️reset, 📥️opening) to accept a snapshot root: that is storage-enforcement code I did not touch and could not prove at load 36. What the stage adds: `snapshotWatchV1` reads the cut at start and, when the process exits after at least 60 s (policy `ledger.exitJudgeMinimumSeconds`), compares the live tree over the whole closure and writes the verdict (en/de notice, ledger row). Short runs cost nothing. Per-target input closure is not wired (the graph's declared inputs would replace the whole-closure compare); open item.
3. **Base cost**: a new lane is seeded from the newest unheld lane (`snapshotSeedV1`: one clone of its folder + its manifest, link targets rebound), then the normal capture copies only the delta. Falls back to the cold capture when no donor exists (first lane of a machine).

## Measurements (real tree, 52,423 files, load 36, nice 10; taken before the 02:05 rule, no further heavy runs after it)
| capture | wall | copied | rounds |
|---|---|---|---|
| cold, no donor (live code) | 190.9 s | 52,431 | 3 |
| warm refresh of the same lane | 21.8 s | 0 | 1 |
| NEW lane seeded from a donor (stage code) | 65.5 s | 1 | 2 |
| second new lane seeded again | 82.6 s | 0 | 1 |
So a new lane costs 66-83 s instead of 191 s (2.3-2.9x), dominated by the directory clone (71 s system CPU under load) and one listing; it is NOT seconds. The first lane on a machine still pays the cold capture. With a fleet store the persistent base + `snapshotRefreshLaneV1` (whole-lane clone, then changelog delta) already works this way; seeding only adds it to the plain path. Known weakness: a donor lane may carry files a previous child wrote besides the lock files (the digest comes from the manifest, so it stays correct).

## Proof (coordinator, nice 10, proof overlay as before)
- `🧊️frozen/🧪️tests`: 16/16 (9 earlier, now without the unknown verdict; new: whole-closure verdict, test-file closure void/valid through the real run, Python oracle of import closure + member directory = `snapshotUsedOfOperationV1`, cargo claim paths, typecheck file list through the real `typecheckCompileV1` with a fake compiler script, donor seeding with held/unheld donors, exit-time judge short/long run). With the existing snapshot suites: 48/48.
- tsc project over snapshot, frozen, used-record, typecheck and the staged native-build file: 0 new errors (3 baseline errors elsewhere, identical to live).
- typecheck module tests on the overlay: 18 pass, 3 fail; live has 1 fail (the real-compiler run); the 2 extra failures are overlay artifacts (the declaration scanner and project list walk the symlinked tree: 2 files found instead of 200+). Not caused by the change, not proven on a worker.
- Stage: `readLandStageV1` valid, 13 entries, no base problems (7 bases fresh at 02:10).
- Never ran: the cargo hook (type-checked only; a real `repo cargo` with consumed-source retention), a real `repo test-file`/`typecheck` in a frozen child, Windows, worker gate, `repo land check`. Heavy proof deferred to the train per the 02:05 rule.

## Open
- run/run-many isolation (storage laws accept a snapshot root) and per-target input closure from the graph.
- The cargo hook records only with consumed-source retention; a dep-info reader for the other cargo paths would close that.
- Whole-closure verdicts are conservative: a long command in a busy tree will mostly end void when nothing was recorded; recording producers shrink that.

# Rev 3 (02:25)

## What changed
1. **cargo, every unit** (`📋️used-record`: `depInfoSourcesV1`, `depInfoFilesOfV1`, `recordDepInfoUsedV1`; native-build hook): the sources claim hook (only with retained sources) is replaced by dep-info for every `compiler-artifact` of the run, built or fresh: the `.d` beside each output (`libx-h.rlib` -> `x-h.d`, binary -> `.d`), paths resolved against the cargo cwd, kept below the checkout. Python oracle for the `.d` parse (escaped spaces, continued rules, empty rules).
2. **Commands and their recorder** (policy `commands`): `cargo` dep-info of all units; `typecheck` plan + compiler file list; `test-file` and `test` with file arguments: import closure + member dir + fixtures. WHOLE-CLOSURE fallback is reachable only for: `test` with project/suite selectors and no file argument, `typecheck` with no path argument, a cargo run that produced no `.d` (a failed run), and `run` / `run-many` (not isolated, see 3). No other command is frozen at all.
3. **run / run-many: law staged, flip NOT done.** `workspaceOfFrozenOriginV1` in the storage law (`♻️reset`): the "Exact Original workspace required" check now also accepts a candidate that is the snapshot root or below it when the receipt named by the environment has exactly this original root and the digest the environment carries (identity of content, not path). Test added to the law's own test file (accept root and below, refuse sibling, parent, other original, wrong digest, missing or broken receipt, no env); the law's 13 existing tests unchanged and green (14/14). Limit: the receipt is trusted, not re-hashed against 52k files. NOT done: switching `run`/`run-many` to `root`, because that law is one of several markers (`workspaceBound`: Source binding, reset intent, recovery ancestry, capsule) and the others are not in TypeScript I could find (no hit for "managed workspace Source binding required" in .ts/.mjs); without one real `repo run` in a frozen root on a worker I cannot tell which marker fires next, and flipping unproven would break every `repo run`. Command for the worker proof: `SEMIO_SOURCE_SNAPSHOT_MODE=on repo run <small target>` and read the first refusal. The per-target input closure is still the whole-closure compare at exit (the graph's declared inputs are not wired).
4. **Capture cost**: with a fleet store (this machine has one: `/Users/Shared/semio-store`, origin g1-server) a command already refreshes from the replica journal and copies only the changed paths (existing tests: only the journal's paths are touched); what cost 66-83 s was a NEW lane (whole clone). Stage: a busy lane now takes the first free numbered lane of the pool (`<lane>-2` ... up to 8) instead of a new pid-named lane, so concurrent and later commands reuse warm lanes (changelog delta, O(changed)); the pid lane is the last resort (test). Not measured on the real tree: load stayed 31-42 for 15 minutes (rule 02:05: wait up to 30 min), so the "< 5 s" target is UNPROVEN; the warm journal refresh is 4-27 ms idle / 0.35-0.55 s with ~10 edits by H95's own measurement (rev 1), the plain no-store path stays 21.8 s.

## Proof (coordinator, nice 10, overlay; load 24-34, small suites only after the first wait)
- frozen 19/19 (new: dep-info vs Python, unit to dep-info mapping incl. fresh units, env names equal policy), snapshot suites 54/54 together with advance, unit-key, lane pool test.
- storage law test file 14/14 (13 existing + the new one) on the overlay with the staged law.
- tsc over all touched TS (snapshot, frozen, used-record, typecheck, law + tests, native-build): 6 lines = the 3 baseline errors, none new.
- Re-check of the 2 typecheck-module fails on a FRESH overlay (real copies of `🏗️build` and `🏃️process`, 6,659 files): 20 pass, 1 fail, identical to live (the real-compiler run fails on live too). The earlier 2 extra fails were overlay artifacts (symlinked scan roots). Not run on a worker.
- Stage valid (16 entries, 9 bases fresh).
- Never ran: the native-build hook (tsc only), real frozen `repo` commands, worker gate, Windows, the < 5 s real-tree measurement.
