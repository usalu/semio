# LIV: no command waits behind a promotion beyond a short policy bound

Dir: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed` (called S below). Scratch: `🗑️generated/liv/`.

## Done
- Root cause, from the code and from live logs. `withPromotionLockV1` made a non-`current` follower leave the lock wait only on a snapshot that was fresh against the live tree at that instant, and gave up only after `lock.leaderMaximumMilliseconds` (30 min) while a leader lived. Under 60+ edits a minute no promoted snapshot is fresh when it lands, so every follower queued for the whole bound. Second source in the trampoline: the coherence loop (`partitionAttemptsV1` = 4 rounds) promoted the door and every kernel again and again, because under churn their captures never agree, and each promotion waited for a leader again. The holder 88870 is `repo service host start`, which re-takes the entry lock again and again (holder.json is rewritten each time), so the lock is never idle for long.
- New rule (one flight, no unbounded loop), in `📤️promotion/🟦️.ts`:
  - `promotionAdoptsV1`: a waiter takes a stored snapshot when it is fresh OR its capture began after the waiter began (`receipt.capturedAtMs >= commandStartedMs`), for every command (before: only `current` commands), also at the re-read under the lock and after unlock. Staged promotions keep the fresh-only rule (they must stage their own candidate).
  - `promotionWaitVerdictV1`: bound `lock.followerMaximumMilliseconds` (10 s) for an ordinary command, `lock.currentMaximumMilliseconds` (90 s) for a demanding one (`current` or `stage`); a holder that is no live leader ends the wait at the short bound. Measured from the begin of the COMMAND (`commandStartedMs`, passed by the trampoline through `🔁️promoter`), so the several promotions of one start share one budget.
  - After the bound an ordinary command runs the newest sound stored snapshot (pointer, text hash and size checked): new status `drifted-served`, one notice in en and de (`driftedServed`, reason `promotion-in-flight`, with pid, seconds, short digest and age). A demanding command still ends `busy` (exit 75 for `current`), never silently on an older snapshot. `waiting` text rewritten (it claimed there was nothing to run meanwhile).
  - Trampoline: `drifted-served` counts as accepted; `partitionRetryAllowedV1` stops chasing coherence once a fallback happened or the command spent its own bound (the start then admits the newest coherent group, as after the fourth round before).
- Policy, schema first: `🔣️.json` `lock.followerMaximumMilliseconds` 10000 and `lock.currentMaximumMilliseconds` 90000 replace `waitMaximumMilliseconds`; `🧬️schema/🔣️.json` closes them (follower 1000..60000, current 1000..120000), adds the text `driftedServed`; type in `🟦️.ts`; README (en and de). No Rust twin exists for this protocol (searched the sealed tree: only status and drift twins, which do not read the lock policy).
- Independent oracle: the Python model `🧪️tests/🔀️interleavings/🐍️.py` now models adoption (a process leaves the wait on a fresh snapshot or one whose capture sequence is after its own begin), exhaustive laws incl. new law "adopted a snapshot captured before it began" and negative control `adopt-any`; corpus refreshed (8 of 400 cases changed); the real implementation is replayed with a strictly increasing injected clock.
- Tests (new `🧪️tests/⏱️bounded-wait/🟦️.ts`, 8 tests): schema/policy order; verdict and adoption grid against an independent SQL model (bun:sqlite); simulation with a simulated clock/scheduler and continuous edits (40 seeds, edit every tick) proving every command ends within its bound, served only fresh or by a capture after its begin, plus the negative control (old fresh-only rule starves, > 0 commands wait beyond 10 s); property test over 300 random edit timings; real `resolveSealedImplementationV1` behind a never-ending lock holder with an injected clock while the tree flips every tick (ordinary: `drifted-served` after 10 s, en+de text with digest and age; demanding: `busy` at 30 s); real adoption (leader captures after the follower began, tree edited again, follower `served`, 1 capture; verified red when the adoption clause is removed); `partitionRetryAllowedV1` table. Updated `🛫️single-flight`, `🗂️store`, fixtures for the new policy fields and semantics.

## Verified by
- `bun test --timeout 120000` of bounded-wait, single-flight, store, trampoline, self-heal, policy, custody: 82 pass 0 fail (465 s at load ~70). interleavings (model corpus, exhaustive explore with 5 negative controls, 160 real replays): green in the first run (34 pass with single-flight, store, policy, bounded-wait). Python `explore quick`: 33522 states, laws hold; `adopt-any` and `skip-validate` break them.
- Rest of the sealed tests (19 files): 116 pass, 3 fail, none of them in my files: self-heal timeout (5 s default under load, passes with --timeout 120000), closure headroom (`bytes 40543989` of the 64 MiB limit fails the headroom check; the tree grew), sweep with a Python-held lock (`busy`). Not mine; not touched.
- Live, because the trampoline and the promoter run from LIVE code: `repo test-file .../🧪️tests/🧬️policy/🟦️.ts` at 00:33 printed my new text several times (`did not finish within 19 s ... drifted-served`) instead of waiting 30 min, and the test itself passed (8.5 s). Total 416 s, but not from waiting on a lock: that command led five promotions itself (door and kernels `preflight`, `runtime`, `pinned`, `utility`, `cache`, 24 to 48 s each, plus a 44 s source snapshot). Honest "before": FLY83 saw waits up to 30 min (23:46 note); I did not measure a clean before because the live trampoline already had the new wait code at my first run.

## Not done
- No clean before/after timing pair of `repo test-file` on a small file: before = FLY83's observation (up to 30 min), after = 416 s with its own 5 serial promotions (not lock waits). The after number will drop when the new `partitionRetryAllowedV1` and the promotion module are in the sealed snapshot and when kernel promotions stop being serial.
- A command that LEADS still pays the whole of each promotion (24 to 60 s per entry under load, serial over the door and the kernels, each with its own 3-4k file capture). I did not change that (restarted commands must promote by design). Candidates: one shared read generation for the door and kernels (SEAL round 3 measured 89 percent identical rows), kernel promotions in parallel.
- The service host (pid 88870) re-promotes the same entry in a loop against the churn; a pause or one promotion per quiet window there was not changed.
- Type check: `repo typecheck` fails before my files (another lane: `openOffloadSessionV1` export missing in 🌐️remote-execution/🚀️offload); a plain `tsc -p` over the closure ran out of 4 GB; a second run with 9 GB: see the line at the end of this file. Files transpile and run under bun.
- Nothing written to Rust; no cargo started.

## Round 2 (coordinator: typecheck, one read generation, service host)
### (1) Typecheck and the `openOffloadSessionV1` error
- Cause: a stale sealed snapshot, as suspected. The SyntaxError (`Export named 'openOffloadSessionV1' not found in module semio-source:...🚀️offload/🟦️.ts`) came from the sealed snapshot the typecheck RAN FROM, captured while the file was cut short. The live file defines it (3 matches); the import paths are right. A later `repo typecheck --local --no-importers <promotion file>` ran clean (`passed, 1 files, 0 errors`, 128 s).
- Why the proof let it through: pointer moves only after syntax, import-path, schema and boot proofs, and `drifted-served` serves only that pointer (text hash and size re-checked, loader present), so it never serves a snapshot whose own proof failed. But the proofs had a gap: a cut-short file parses, its import paths resolve, and the boot check loads only what the entry evaluates, so a missing NAMED export is first met at link time by the first command that loads that module.
- Fix: new proof `missingExportRowsOfSnapshotV1` (`📤️promotion`), run with the import proofs: every relative named import (type-only skipped, `export *` targets skipped) must exist in the target's exports (Bun scan plus interface/type/enum names). Row text `exportMissing` en/de (schema key added). Test `🧪️tests/🔭️named-exports` against the TypeScript compiler as oracle (11 corpus cases incl. truncated target, multi-line import, renames, re-exports, comments and template text; 2 tests). Run over 4 live snapshots (3900 to 4200 files): 0 rows (no false positive; an earlier regex produced 9 and was fixed by anchoring); cost 2.5 to 7.6 s per promotion under load.
- `repo typecheck --local <sealed dir>`: run 1 failed with `SQLITE_BUSY` in the partition store of an older sealed door (exit 75, `withPartitionStoreV1`, retries exhausted at load; not a type error); run 2 on the whole sealed directory (68 touched files, 19 importers, project library) was still running after 25 minutes at the time of writing (queued on the shared typecheck resource); its output is `🗑️generated/liv/tc3.txt` (rc= line at the end). The single-file run `repo typecheck --local --no-importers 📤️promotion/🟦️.ts` passed (0 errors) on a snapshot taken before my round-2 edits. Not yet proven clean for the whole directory: run it again after the install.

### (2) One shared read generation, kernels in parallel
- `🚦️trampoline`: one read generation per round of one start (`createNxAuthorizerReadSessionV1`), passed to the door and every kernel promotion; the kernels of a start are promoted as a batch (`promoteBatchV1`, at most `promotion.verify.stageParallel` = 4 at a time, one failure does not stop the others, order of results kept), also in the coherence loop (a new generation per round). A command now leads the door promotion plus one parallel batch, not five serial promotions; bodies read each file once per generation.
- Soundness fix found on the way: a snapshot captured inside a generation was stamped with the begin of ITS capture, but its bytes may be older (the generation began earlier). The receipt now carries `min(capture begin, generationStartedMs)`, so adoption (capturedAtMs >= waiter start) never hands a waiter bytes older than its start.
- Tests `🧪️tests/🧺️shared-generation` (4): batch limit, order, failures; one generation and one start per round; kernels overlap and never exceed the bound; the generation stamp (red before, green after). Existing trampoline tests unchanged and green.
- Live: the second typecheck run printed several `Promoting ... ` lines at once (parallel kernels).

### (3) Service host re-promoting the same entry
- NOT fixed, not reproduced: pid 88870 (`repo service host start`) ended before I could inspect it; `promotions.jsonl` of every entry shows 0 publications by that pid, so its repeated `holder.json` rewrites were lock takes that ended `served`, `blocked` or after a capture, never a publication. No blocked record exists now. I did not invent a guard without evidence (a per-process promotion cap would turn a restart loop into an exhausted host).
- Where to look next if it returns: the restart loop of `🧷️format-stamps/🔄️reexec` (a worker that ran `progressMilliseconds` resets the restart count, so a long-lived host that yields to a moved stamp restarts, promotes door and kernels, and repeats); posted to MEM in coordination.md, I touched no resident-host code.
- Cosmetic: `driftedServed` printed `process 0` when the holder file was gone between polls; now `?`.

## Type check result (round 1, superseded)
`tsc -p` over the closure ran out of memory at 4 GB and 9 GB; superseded by the repo typecheck above.

### Tests after round 2
- 80 of 83 pass in the first run of (bounded-wait, shared-generation, named-exports, single-flight, store, trampoline, policy, interleavings, verified-capture, blocked-reason, partition); the 3 fails were the new static proof firing on fixture label `X` (`export const w`), which modelled a load failure by a missing export. Fixture `X` now throws on import (`export const v="X";throw Error("X");`); store, interleavings (400-case corpus replay), verdict and processes: 35 pass 0 fail afterwards.

## INSTALL REQUEST (updated)
Install with the next flight, TypeScript and JSON only, no cargo. Files under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed`: `📤️promotion/🟦️.ts` (adoption rule, bounded wait, `drifted-served`, generation-stamped `capturedAtMs`, `missingExportRowsOfSnapshotV1`), `🚦️trampoline/🟦️.ts` (shared generation, `promoteBatchV1`, `partitionRetryAllowedV1`), `🔁️promoter/🟦️.ts`, `🔣️.json` and `🧬️schema/🔣️.json` (lock bounds, texts `driftedServed`, `exportMissing`), `🟦️.ts` (policy type), `README.md`, tests under `🧪️tests` (⏱️bounded-wait, 🧺️shared-generation, 🔭️named-exports, 🛫️single-flight, 🗂️store, 🔀️interleavings incl. 🐍️.py and 🔣️.json corpus, 🧫️fixtures). Before the flight: run `repo typecheck --local` on the sealed directory once the queue allows (tc3.txt) and treat a red there as a stop. The trampoline and promoter already run LIVE (they load from the tree), so the parallel kernels and the shared generation are in effect for every `repo` command now; the promotion module (bounded wait, new proof) reaches commands when the next promotion lands. If any repo command misbehaves, the first suspect is `promoteBatchV1` in the trampoline; tell LIV.

## Round 3

### Done
- Partition-store `SQLITE_BUSY` in a reader: cause is `readPartitionPinV1` (called by every trampoline start and the sealed door through `🚪️entry`) going through `withPartitionStoreV1`, i.e. opening the store with write intent (`BEGIN IMMEDIATE` plus `CREATE TABLE IF NOT EXISTS` and the dead-pin `DELETE`). WAL and `busy_timeout` were present (200 ms slice, 60 s deadline); the reader still queued behind any writer for the whole deadline and threw `SQLITE_BUSY` once it ran out. Fix: `readPartitionPinV1` now opens the file read-only (a pure WAL read), never creates the file or tables, never deletes; a pin whose owner ended reads as gone and its row is removed by the next writer (`livePins`/`heldPin` unchanged).
- Test first (red: reader took 3978 ms of a 4000 ms writer hold, second test failed likewise), then green: `🧪️tests/📖️partition-reader/🟦️.ts` runs two real processes (one holds `BEGIN IMMEDIATE`, one reads through the real module) and asserts found, no error, under 2 s; dead pin reads as gone with the row left in place; absent pin and absent store read as `undefined`. Oracle: `bun:sqlite` writer/inserter process independent of the module.
- Service host loop left with MEM as instructed.

### Verified-by
- 14 files (the eleven sealed files plus `partition-reader`, partition `retention` and `promotion`): 96 pass, 1 fail. The one fail is `🔀️partition/📌️promotion.ts` "a command born in a source snapshot ...", a source-text assertion that `📜️script.ts` contains `this.originalRoot);` twice (found once); `📜️script.ts` is not a LIV file and not touched by this lane.
- Typecheck of the whole sealed directory (`tc3`) was still running after 1750 s (shared with other typechecks); result not yet available when this was written.

### Not-done
- Green whole-directory `repo typecheck` (still running; will be recorded below when it ends).

### INSTALL REQUEST (addition)
- New file `🧪️tests/📖️partition-reader/🟦️.ts`; modified `🔀️partition/📌️retention/🟦️.ts`. Everything else as listed in Round 2.

### Round 3 closing: typecheck
- Whole sealed directory `repo typecheck --local` (tc3, 87 files): 2 errors, both fixed (`🔁️promoter/🎟️capacity/🧪️tests/🟦️.ts` fixture reserve port lacked the new `serve`/`rebuild` members of `reserveRootCommandCapacityV1`; `🧪️tests/⏱️bounded-wait/🟦️.ts` `toBe` cast to `"wait"|"fallback"`). Re-run (tc4, 88 files): 1 error, in my new `📖️partition-reader` test (`db.run` bindings must be an array), fixed; that file alone then `typecheck: passed, 0 errors`. Both whole-directory runs list 20-21 errors "elsewhere not counted" (outside the sealed directory, not LIV). The "Not-done" typecheck item above is closed.
- INSTALL REQUEST additionally: `🔁️promoter/🎟️capacity/🧪️tests/🟦️.ts` (test fixture) and `🧪️tests/⏱️bounded-wait/🟦️.ts` (cast).

## Round 4

### (1) `📌️promotion.ts` red
- Invariant: a command born in a source snapshot passes the ORIGINAL checkout (`this.originalRoot`) as the root of the sealed store, both to `repositoryCargoPreparationStorageV1(original, implementation)` and as the 7th argument (`sealedRoot`) of `runOwnedBuildInvocationV1`. `📜️script.ts` is identical to HEAD (`git diff HEAD` empty) and the invariant holds at both call sites (line 50 and line 116); only the string `this.originalRoot);` appears once instead of twice because the first call passes `this.originalRoot, this.implementationRoot)`. The product is not broken; the test was.
- Replaced the regex count with a TypeScript-compiler walk of `📜️script.ts` that collects the exact argument of each call (`runOwnedBuildInvocationV1` arg 7, `repositoryCargoPreparationStorageV1` arg 1) and asserts both are `this.originalRoot`. 2 pass.

### (2) Typecheck time profile (`.cache/f/runs/*/output.log`)
- 1 file, `--no-importers`, 403 s total: snapshot 56 s, machine memory queue 291 s, compiler 6 s, rest negligible. 88-file run, 1833 s: snapshot 108 s (full copy of 201984 files), 300 s waiting for owners of 4 stale generated outputs (another lane is bounding that now: `staleRefreshMs`), compiler 211 s, memory queue the remainder. So the compiler is 1 to 12 percent; the memory queue is the biggest part.
- The queue lines say "an earlier request has priority for the next reservation (need 4096 MB; 0 MB spare = 14.7 GB available - 2.4 GB compressed - 4 GB floor - 5.9 GB reserved but not yet resident)". The estimate store shows the single class `gate-typecheck` ranging 227 MB to 6354 MB per run, so a 1-file check was asked for 4096 MB.
- Done test-first (red then green, `🛂️capacity/🧪️tests/🟦️.test.ts`, 4 pass): a selection of at most `compiler.small.maximumFiles` (40, policy and schema) files asks for `compiler.small.megabytes` (1024) in its own learned class `gate-typecheck-small`; the file count is read from the `files` list of the configuration (`typecheckSelectionFilesV1`), never guessed; both compile paths pass it.
- Live result: the request dropped to 1024 MB (log: "need 1024 MB", "admitted ... 1024 MB reserved"), but the single-file run still waited 291 s (total 293.5 s): the queue is strictly ordered ("an earlier request has priority") and the machine has 0 MB spare because of reservations that are not yet resident, so a smaller request does not jump the queue. The biggest remaining part therefore lives in `🌡️host-capacity/📏️decision` (admission order and the charge for reserved-but-not-resident memory), which another lane is editing right now; not changed by LIV. Recommendation: let a request that fits the spare memory pass an earlier request that does not fit, and release the "not yet resident" charge of reservations after a bound.

### (3) Errors outside the sealed directory
- `repo typecheck --local --all-errors` on the sealed directory: 22 errors, none inside it except one of mine (`🔬️typecheck/🟦️.ts(247)`, argument placement of the new parameter, fixed). The other 21 sit in 11 files that other lanes are editing (line numbers moved while reading; `decision` changed 3 min earlier); owners and details posted in `coordination.md`.

### Final whole-directory typecheck (sealed dir plus `🔬️typecheck/🛂️capacity`, 92 files, 1786 s)
- `0 errors, 0 declaration drifts`, but the verdict is `FAILED` for a reason that is not a type error: 3 generated outputs (`@semio-tech/framework-actor-rs:typegen`, `ui-contract-rs:generate`, `ui-rs:generate`) are older than their inputs; their owners were asked and gave no answer within 300 s, and the new status rule (another lane's `typecheckStatusV1`) fails a check whose stale outputs were not refreshed. Refreshing them means running those Rust generators, which belong to other lanes; not done by LIV. The 21 "errors elsewhere" are the list posted in `coordination.md`.
- Test results this round: `📌️promotion.ts` 2 pass; typecheck `🛂️capacity` tests 4 pass; typecheck `🧪️tests/🟦️.ts` 42 pass, 3 fail at the 5 s default (declaration scanner twice, "one real run"); with 150 s timeouts 7 pass and "one real run" still fails at 150 s because the real capacity gate sits in the machine queue (same queue as above).

### INSTALL REQUEST (addition)
- `🔬️typecheck/🛂️capacity/🟦️.ts`, `🔬️typecheck/🛂️capacity/🧪️tests/🟦️.test.ts`, `🔬️typecheck/🏃️local/🟦️.ts` (one argument), `🔬️typecheck/🟦️.ts` (one argument), `🔬️typecheck/🔣️.json` and `🔬️typecheck/🧬️schema/🔣️.json` (`compiler.small`), `🏛️sealed/🧪️tests/🔀️partition/📌️promotion.ts`.

## Round 5

### (1) Stale generated outputs never fail or wait
- Who: the bounding (`staleRefreshMs` 300 s, `boundedSignalV1`, `unrefreshed`, `typecheckStatusV1`) was added by another lane in `🔬️typecheck/🟦️.ts`, `🏃️local/🟦️.ts` and `⌨️command/🟦️.ts` (the last still mid-edit: it uses `producerStallMs` and the text `typecheck.producer-stalled`, which are not yet in the policy, schema or texts); I changed only the verdict and the wording. The product already refreshes a stale output itself (`produceTypecheckInputsV1` runs `repo run <project>:generate|typegen` or one `repo run-many`, each with its own capacity grant).
- New rule, test-first (vectors red, then green): a refresh that outlived its bound, failed, or whose generator is being edited never fails a check and never waits longer than the bound: the last existing output is used as it is and listed (`unrefreshed`), the totals line says so in en and de (`totals.passedStale`, `row.unrefreshed` reworded), and the errors counted against it still fail. Changed: `typecheckStatusV1` (TypeScript) and `status` (Rust twin, source only, no cargo run), vectors `🏃️local/🧪️tests/refresh-outcomes.json` (two rows flip to passed, two new rows keep errors and drift failing), five assertions in `🧪️tests/🟦️.ts`, schema description of `unrefreshed`, new test "STALE OUTPUTS" (en and de rendering).
- Not run: the Rust twin test (`cargo test` of the local workflow); the Rust edit is one line and shares the vectors, a CARGO lane must run it.

### (2) Typecheck tests and the machine queue
- The compile request has an optional `capacity` port (`TypecheckCompileV1`), passed to `withTypecheckCompilerCapacityV1` as `hold`; the logic test "one real run without the machine queue" injects an immediate grant (2.6 s instead of queueing). One smoke test "SMOKE with the real machine queue" keeps the real gate with a measured bound (`Date.now()-began < policy.budgetMs`, timeout `budgetMs + 60 s`).
- The two declaration tests were not queue-bound but CPU-bound parses of the whole library (3 to 7 s); they now have a 120 s timeout. `scratch` uses `realpathSync` of the temp directory (on macOS `/var` vs `/private/var` made tsc print paths that the checker counted as "elsewhere", so the type error was missed).
- The drift law test found 4 real undeclared exports (`nxBuildDependencySourcesSealedV1`, `nxBuildDependencySourceLiveChangesFromV1` in the nx-plugin implementation `.d.mts`; `nxBuildDependencySealedV1`, `nxBuildDependencyImplementationLiveChangesFromV1` in the library `🟨️.d.mts`); declarations added (documented). 
- Results: typecheck tests plus local workflow plus capacity tests: 53 pass, 0 fail.

### INSTALL REQUEST (addition)
- `🔬️typecheck/🟦️.ts`, `🔬️typecheck/📖️texts/🔣️.json`, `🔬️typecheck/🧬️schema/🔣️.json`, `🔬️typecheck/🏃️local/🦀️.rs`, `🔬️typecheck/🏃️local/🧪️tests/refresh-outcomes.json`, `🔬️typecheck/🧪️tests/🟦️.ts`, `⚡️caching/🚀️bootstrap/🔌️nx-plugin/🔏️implementation/🟨️.d.mts`, `🟨️.d.mts` of the library.

### Round 5 status: final whole-directory typecheck NOT run
- The coordinator announced a quiet window (until FLY83 posts LANDED) after my run had started; I stopped that run (only my own pid) and will not start another until then. Single-file checks stay allowed. Pending: `repo typecheck --local <sealed dir> <typecheck dir>` once the window ends; expected green because stale outputs no longer fail a check and the earlier runs showed 0 errors in these files.

## Round 6

### (2) Pending red `typecheck.producer-stalled` / `producerStallMs` closed
- Lane check: `⌨️command/🟦️.ts` untouched for 478 min, `📖️texts/🔣️.json` 432 min, `🔣️.json` 73 min: quiet well over 30 minutes, so I finished it. Test-first (red: the producer error rendered as `unknown-key`): the test starts a silent child with a 300 ms stall bound and expects the stop, the named target, and both languages in `📖️texts` (all four placeholders), plus the declared bound in the policy and the schema.
- Added: `producerStallMs` 180000 in `🔬️typecheck/🔣️.json`, in the schema (integer, minimum 1000, required), and the text `typecheck.producer-stalled` (en and de) in `🏗️build/📖️texts/🔣️.json`. The 54 typecheck, local and capacity tests pass except the declaration test below.

### (1) The two declaration tests without 120 s timeouts
- Removed the timeouts. Both now compare once per content: the verdict of a file (scanner against the TypeScript parser) and of a pair (`typecheckDriftV1` for the pair) is stored in a digest-keyed index in the machine temp directory, keyed by the digest of the text(s) plus the digest of both scanners and the oracle; an unchanged file is never parsed again and a changed scanner invalidates everything. 
- Measured on this machine (load 57 to 110): cold 10 to 20 s (parses everything once), warm 3.5 to 4 s per test. What is left is not parsing: `typecheckAllPairsV1` and the test's own tree walk take about 3 s for 29000 directory entries, so a warm run fits the 5 s default alone but can exceed it under heavy load or next to the real-queue smoke test (7.6 s once). A cold first run after a scanner change cannot fit 5 s. Removing the walk (a stored file list keyed by directory stamps) is the next step if this stays red; not done.

## Round 7

### Stored file list keyed by directory stamps
- New module `🔬️typecheck/📇️listing/🟦️.ts` (`listIndexedFilesV1`): one walk for the product and the tests; a directory whose modification stamp equals the stored one is not read again (stored names used), changed or unknown directories are read, vanished ones dropped; the index is replaced when the rule signature differs or the file is corrupt or foreign; written atomically; cancellable (`signal`) and reporting progress. Test-first (`📇️listing/🧪️tests/🟦️.test.ts`, 4 pass): equality with a plain walk, zero directory reads on an unchanged tree, exactly the changed directories re-read after an add and after a rename, replacement of a corrupt or differently ruled index, cancellation and progress.
- Wired: `scanFiles` (so `typecheckImportersV1` and `typecheckAllPairsV1`, which gains optional `cacheDirectory` and `control`) read the listing of the machine cache. Measured on this machine at load 56 to 110: `typecheckAllPairsV1` 3.0 s per call before, 0.6 to 1.0 s warm now (one `stat` per directory).
- Tests: the cold first walk happens in a `beforeAll` (600 s, cancellable by timeout signal, progress on stderr every 4000 directories); the timed declaration tests only read the stored listing and the digest-keyed verdict index. Run twice back to back: both under the 5 s default; whole typecheck, local and capacity and listing set: 58 pass, 0 fail.

### INSTALL REQUEST (addition)
- `🔬️typecheck/📇️listing/🟦️.ts`, `🔬️typecheck/📇️listing/🧪️tests/🟦️.test.ts`, `🔬️typecheck/🟦️.ts`, `🔬️typecheck/🧪️tests/🟦️.ts`.

## Round 8

- Typed loaders instead of casts: `readRefreshOutcomesV1` (shape of every vector row checked, a wrong row fails at the loader) and `targetOf` (SQL oracle row, text target required). Both files pass under bun and type-check.
- `repo typecheck --local --all-errors` on the sealed directory plus `🔬️typecheck` (126 files): 17 errors, then 9 after my fixes (765 s). Fixed (owner quiet for over 30 min): heal `mounts?.[0]`, remote-cache fleet `aborted` check, dropped-keys explicit field (erasable syntax), cas volume async wrapper, orphan-state-roots `detach(device,force,image)`, replica materialise and change-sets gate `known.sha256??null`, and my own vectors loader.
- 9 remaining errors, all in files whose owners were active within the last 40 minutes (details in `coordination.md`): host-capacity gate (text key `backfilledCold`), `🌡️host-capacity/🟦️.ts` (policy and options shape at 159, 180, 369; MEM backfill work), `🔁️replica/🟦️.ts` (2912, 2919 `Int32Array` vs `number[]`), change-sets `🚦️gate` (113, 117 event kinds `set-*` not in the event union). Not touched by LIV; a clean whole-library typecheck needs their owners.
- No error remains in the sealed directory or in `🔬️typecheck`.

### INSTALL REQUEST (addition)
- `🔬️typecheck/🏃️local/🧪️tests/🟦️.ts`, `🔬️typecheck/🏭️generated-inputs/🧪️tests/🟦️.test.ts`, process native-build boot recovery `🩺️heal/🟦️.ts`, `🌐️remote-cache/🛰️fleet/🟦️.ts`, `🌐️remote-cache/🪦️dropped-keys/🟦️.ts`, `🗄️cas/🧊️volume/🟦️.ts`, `🧹️cache-gc/🧟️orphan-state-roots/🟦️.ts`, `🔁️replica/🛬️materialise/🟦️.ts`, `🔁️replica/🧳️change-sets/🚦️gate/🟦️.ts`.

## Round 10 (routing reds and whole-library typecheck tc13)

Done
- Routing folder reds: `🧹️cleanup` canonical fixture no longer asserts a retained outer error (contained attempt keeps its own failure; the idle expiry stays observed); `🛑️owned-cancellation` asserts the abort/finally guard with the TypeScript compiler instead of source text; `📊️profile` reads the consumer module (directory) for the neutral name and none for the retired one; `⏲️expiry/⏳️following` vector gets `wallClockGranularityMilliseconds: 1`; features drain, progress, renewable-cleanup-funding run through new `🧪️tests/🌱️fixture-root/🟦️.ts` (own root birth, no nested envelope) and pass via `repo test-file`.
- tc13 (95 errors) fixes: remote-cache sizing (`server.sizing.minimumBytes/maximumBytes`) in 6 tests; typecheck listing skips `🧩️native-config`; erasable-syntax test; host-capacity light-lane, cold-backfill (`startMs`, policy type), ladder; identity `🟨️.d.mts`; native-chain, fleet, sidecar ready (3), graph persist, closure-selection, admission (+ `catalogBuildContributionsV1` declaration), volume, replay (typed stub observation), tiers, pace, delete-breaker, fixed-images (`attach-readonly` code), sidecars (`tick` retirement), root-artifact.

Not-done (routed in coordination.md)
- Stale tests of removed designs: machine-state `dependencies-state.test.ts`, storage-gate `lane-grow.test.ts`, ingress `steps`; red test-first `superseded-progress`; scratch files `birth/🟦️-orig06.ts`, `path-emoji-statutes/🟦️-dev.ts`, `plan-tmp.ts`; ATM replica entry tests (15 errors).

INSTALL REQUEST additions: all files named above (test files, `.d.mts`, `🔣️.json` of typecheck policy, `🌱️fixture-root`).

Round 10 addendum: identity twin `🟨️.mjs` now reads darwin start in milliseconds via `darwinTimevalMillisecondsV1` (twin of the .ts), vector row added in `🧪️tests/darwin-timeval.json`, twin test extended; deleted stale tests (dependencies-state, lane-grow, ingress steps) and scratch files (-orig06, -dev, plan-tmp); all expect<unknown> replaced by typed values; tc17 green after the last fix. INSTALL REQUEST: identity `🟨️.mjs`, `🟨️.d.mts`, the twin test and `darwin-timeval.json`, admission test.

## Round 11

Done:
- superseded-progress product: schema `ProgressScope`/`ProgressPlan` (closures `🧬️schema`), `planSupersededProgressRetirementV1` (🪟️policy), `retireSupersededBuildGraphProgressV1` (members 🔎️scan), en/de refusal texts in caching `📖️texts`; test 3/3 green. No Rust twin exists for policy or scan (only the digest has one).
- busy-candidates: no source extraction any more. closures `🟦️.ts` exports `chooseOptionalGroupInvalidationV1` (pure choice) and `invalidateOptionalGroupsAvoidingBusyV1` (the busy-skip loop with an injected `OptionalNamespaceAcquireV1` port, real namespace writer by default via `invalidateGroup`). The test drives the real loop with a port that reports chosen sources busy; 1 pass.

Also: the loop has a `stillNeeded` port (default: deadline, window and free-space check of the headroom loop) asked before each retry after a busy skip; vitest native-config fixture made erasable (the earlier skipDirectories entry only filters wasm discovery and was removed).

Verified-by: bun test of both tests (3/3, 1 with 23 checks); typecheck of the touched files 0 errors in them; whole library before the last fixes 9 errors / 10 drifts, remaining ones routed in coordination.md (cleanup command check(), entry and mesh .d.mts).

Not-done: real-fixture group tests (♻️groups/🟦️.ts) are red at fixture setup (storage backing backend mismatch, routed); a final whole-library typecheck to 0 waits for the routed owners.

INSTALL REQUEST: none beyond the files above.

### Round 11 addendum

Done:
- warden layering: `process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts` imports no product; doors are a required port (`unadmittedWardenRootsV1`, `HostWardenLoopOptionsV1.doors`), `memoryLowAvailableBasisPoints` default 2000 lives in the warden schema, `⌨️main` (composition root) passes `REPO_LIGHT_WARDEN_DOORS_V1` and the bound policy. New test `🛡️warden/🧪️tests/🔌️injected-doors` (fake doors, schema default, bundle names no product); Vitest bundle test green (3/3).
- groups recheck of the busy-skip loop (`invalidateOptionalGroupsAvoidingBusyV1`, `stillNeeded` port): `repo test-file` on `♻️groups/🟦️.ts` 1 passed.
- vitest native-config fixture made erasable; the earlier `skipDirectories` entry (wasm discovery only) removed.

Verified-by: final whole-library typecheck (tc24): 13 errors, all in MEM host-capacity (half-reverted ladder: broken syntax in `🧪️tests/🧗️ladder/🚪️gate`, grant/ladder priority types, two arity errors), 1 declaration drift (mesh `gateClosureFileV1`, RCU); none in my files.

Not-done: reaching 0 depends on MEM and RCU; routed with file and line in coordination.md.

INSTALL REQUEST: unchanged (none beyond the files named above).
