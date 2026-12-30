# Tooling slot batch, 22 December

Nothing is live. All file names are files of this ticket folder.

## Parts

| Part | Patch | Files | State |
|---|---|---|---|
| 1a | `tooling-slot-stage1a.patch` | 29 | applies alone on the live tree; waits for the coordinator's go |
| 1b | `tooling-slot-stage1b.patch` | 18 | stays unapplied (publication, held conflicts, replica) |
| 2 | `tooling-slot-stage2-native.patch` | 30 | only with a native build; applies on top of 1a alone |

`tooling-slot-batch.patch` is all three (76 files). Each has a `.reverse.patch`. 1a, 1b, 2 in order give the batch tree; the reverse batch and the reverse of 1a restore the starting tree; 1a and the batch pass `git apply --check` on the live tree. Rebuild with `tooling-slot-scripts/build.py`. The former `tooling-slot-stage1-live.patch` is deleted.

**Publication.** The coordinator decided that rows 13, 15 and 17 stay in 1a, although sealed `repo` implementations capture their files (the next recapture publishes a new implementation once the gates open). Own test runs set `SEMIO_REMOTE_CACHE_UPLOAD=false`. None of the 1a files is a held-conflict file.

## Rows

| # | Patch | Purpose | Part |
|---|---|---|---|
| 2 | `python-host-bytecode` | The Python test host leaves no byte-code cache | 1a |
| 3 | `test-registration-inline-modules` | A Rust test file behind inline modules counts as reachable | 1a |
| 6 | `twin-cases-wirejson` | Renewed twin vectors; Rust replay not run | 1a |
| 8 | `hub-loss-rust-vector` | Rust test only; uncompiled, so not a tested row | 1a |
| 13 | `warden-booked-limit` | Cancel limit is the booking; source inventory repaired; digest failure reported | 1a |
| 15 | `walk-image-cleanup` | Walk snapshot directories are removed on every exit path | 1a |
| 17 | `cache-gc-tool-baseline` | Merged cache-gc command and the tool-check baseline | 1a |
| new | `fleet-staged-proof` | `verifyStaged` restored in fleet setup and built artifacts: a refused signature keeps the current output | 1a |
| new | `image-growth-remedy` | The overflow remedy registers again (the file of `d9a463a0f42c`); replaces the live queued removal-only maintenance | 1a |
| 1 | `replica-test-isolation` | Test worktrees never reach the account-wide replica service; no test run | 1b |
| 4 | `sealed-verdict-judges` | Edits the held-conflict files | 1b |
| 5 | `managed-tool-wait` | Test-file runner; captured, so it publishes | 1b |
| 9 | `schema-scope-units` | 1 Rust file | 2 |
| 10 | `twin-required` | 2 Rust files, 6 norm dialects | 2 |
| 11 | `compliance-twins-and-string-lengths` | Repo half; the norm half went live at 10:59, not by me | 2 |
| 14 | `retained-run-measured` | A wrapped run is measured; uncompiled | 2 |
| 16 | `decoder-close-source-turn` | Rebuilds up to 3,300 packages: only after the norm tests or in a build pause | 2 |
| new | `cli-root-diagnostic` | `write_terminal_diagnostic_raw` restored. Precondition: without it the CLI does not compile, so neither stage 2 nor a release build can be built (blocker g1-m08-687) | 2 |
| new | `reinstall-log-identity` | Identity checks of the reinstall log files restored; uncompiled | 2 |

Not in the batch: `module-hold-rust` (stale: the live files changed on 22 December), `capacity-second-build-live-batch` and `capacity-lean-offload-start` (need a hand merge, owner `afda27605090982ad`), `capacity-held-shrink-and-small-lane` (still changing), `replica-second-binary-*` (excluded by order), `capacity-second-build-rust` and `promoter-merge` (already live), `serial-fleet-policy-draft` (old draft).

## Native build tasks

1. Compile and run the Rust tests of rows 8 to 11, 14 and 16 (linked parent, schema walk, twin projection, retained measurement, decoder close).
2. `module-hold-rust` (not in the batch): the receiver-side check is still open.
3. New: read-only queries run without a command grant.
   - Evidence: `repo tools verify chromium` succeeded after 18 min 55 s, nearly all of it waiting for a memory grant (blocker g1-m08-647).
   - Today: the catalogue already marks queries (`effect: "query"`, generated `query_route`), and `localNativeQueries` in the build door lists a few that skip the script route. `tools verify` is a query but not in that list.
   - Rule: a route with `query_route` true takes no command grant; a command keeps its grant.
   - Vector: `native-query-without-grant-vector.json` (full ledger: queries answer, commands wait). It extends the rows of `⌨️cli/🧪️tests/🧫️fixtures/🚪️entrypoint/query-route.json` with `grant`.
   - Open for the implementer: `tools verify` starts the pinned tools to read their versions. Without a grant that memory is uncharged; the floor has to cover it, one tool at a time.
   - Not verified: I did not trace the exact call that takes the grant for `tools verify`.

## Test results of 1a, before and after

Same scratch copy, one file at a time, `bun test`; no cargo, no replica or fleet run.

| Group | Files | Before pass/fail | After pass/fail | Failing files |
|---|---|---|---|---|
| warden (row 13) | 78 | 373/36 | 386/31 | 16 to 14 |
| cache-gc (row 17) | 52 | 232/31 | 240/29 | 18 to 16 |
| fleet and image growth (new rows) | 50 | 197/43 | 204/37 | 12 to 8 |
| rows 2, 3, 15 and booked limit | 10 | 8/4 | 17/2 | |
| total | | 810/114 | 847/99 | |

No file fails more after than before. Within the new rows: fleet setup 11/2 to 13/0, built artifacts 7/0 to 8/0, image growth 9/4 to 13/0.

The raw run of the last group gave 15/4: the scratch copy has no managed Python, so the byte-code test (row 2) and the synthetic registration test (row 3) failed on that. Both were rerun with the project interpreter and pass; the registration test fails without row 3. The two remaining failures:

- Registration corpus law: fails before and after. Against the live tree it finds 80 unreachable new Rust test files without row 3 and 78 with it, and 105 stale list entries.
- `walk-farm/🧪️tests/🟦️.ts` does not load: it imports `ownerWalkFarmBindingV1`, which neither the live module nor HEAD exports.

Rows 6 and 8 have no test in this run (row 6: see the wire-twins figures below; row 8: Rust, uncompiled).

## Applied, 22 December 18:17

1a without `image-growth-remedy` is live (27 files; batch patch now 74). Source inventory 3/0, `repo leases status` exit 0, EN 1995 and EN 1998 kept compiling, queue unchanged; row 6 vectors checked against JavaScript (39 round trips, 2304 collations, 0 wrong). Row 8 stays uncompiled. `repo cache gc --dry-run`: see the last line of this section. Rows of the parts table and counts above are from before the removal. `image-growth-remedy` moves to the next batch as a two-sided merge (not finished).

## Warden takeover and cold start

**Why candidates exit.** Warden 15030 (started 20 December) passes `--handover <pid>`; today's entry expects a JSON claim and exits 75 without output (reproduced in an isolated directory; the live candidates were captured with `--handover 15030`). The candidate refuses, not the old process. All candidate failures in `warden.log` come after the start line of 15030, the last warden start; those with errors printed are imports that broke while sources were mid-edit. The parent records neither exit code nor signal, and the refusal prints nothing: `warden-candidate-exit.patch` records the exit (test fails without it, 4/0 with it; not applied).

**The new code, all in scratch directories, mode observe:**
- Cold start of the real entry for 270 s: ticks, state written, a 1700 MB grant published as 1700, nothing cancelled.
- On a copy of the real capacity folder: 3 grants, 3696 MB published, no error line, nothing cancelled.
- Takeover from a new owner to a new candidate: released, new warden ticks, lock removed on SIGTERM.
- `ensureHostWardenV1()` from live source: `spawned`, warden started.
- Booked-limit test 5/0.

**Not proven.** A sealed kernel captured before 1a carries the inventory with the missing file, so it probably cannot start a warden. Ending 15030 is therefore safe only when followed at once by a start from live source:

```
kill -TERM 15030
bun -e 'const {ensureHostWardenV1}=await import(process.cwd()+"/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts");console.log(ensureHostWardenV1());process.exit(0)'
```

`tooling-slot-scripts/warden-takeover.py --go` does this with the PID and command check, observe mode for 10 minutes and the mode restored (run at 19:08, see below). No supported switch stops the attempts of 15030: `warden/mode` does not affect takeover.

An admission gate ensures a warden only when its caller passes no directory; the library callers behind `repo capacity run` always pass one. Test-file runs, native builds and sidecar/worker ensure it themselves.

## Dry run of the collection after 1a

Finished 19:03, exit 0 after 41 minutes: no failures, 42 area plans without removals, machine plan not converged (rust 5.2 GB over quota), shared store step `locked`.

## Why `cache gc` leaves the shared store (analysis, next batch)

- The store is the last step of `cache gc` and is skipped with `--area` or `--within` (not with `--except`). The soft watermark always passes `--area=unit-cache,cargo-store,source-snapshots`.
- It asks for the store lock without waiting and reports `locked`; `cache cas gc` runs as operator and waits.
- `--reclaim` is not handed to the store, which only evicts down to its own cap.
- Proposal: below the reserve run the store step also for area-limited runs, wait bounded for the lock, report `locked` as not collected. Vectors over arguments, free versus reserve and lock held.

## Takeover run, 19:08

`warden-takeover.py --go`: 15030 ended, new warden 45558 (code cb138aaca5e63085) on the first start, 5 grants / 7884 MB published before and after, observe until 19:18 without a cancel decision, mode file removed, enforce.

## Next batch, applied 19:19:49

- `snapshot-sweep-owned-folders.patch`: `📸️snapshot/🟦️.ts:923` sweeps `~/.l` after every snapshot command; `🪨️lane-store/🟦️.ts:237-256` removed any folder there without live lease or root receipt, also foreign ones such as `~/.l/norm-frozen`. Now only real directories named by a checkout hash that hold a lane base.
- `cache-gc-store-below-reserve.patch`: below the reserve area-limited runs collect the shared store too and wait for its lock. No end-to-end run.
- `warden-ensure-named-directory.patch`: the gate ensures a warden when the named directory is the machine ledger.

`warden-candidate-exit.patch` went with them: 14 files, `next-batch.patch` and `next-batch.reverse.patch`. Tests on live 2/0, 1/0, 1/0, 4/0; leases and scheduler status exit 0; all 3 grants kept. The warden handed over by itself at 19:20:51 (pid 29648, code c56fe3b07c819389, enforce).

A sealed `repo test-file` started a warden in an isolated directory (proof for the 1a snapshot).

## Image growth (prepared, not applied)

Decided: the committed exclusive-image design. See `build-pause-order-2026-12-22.md`.

## Tests of the first batch (made before the split)

Run in an APFS copy without links into the live tree (`bun test`, one file at a time under a 600 MB grant). No cargo, no replica or fleet tests. So rows 1 and 7 have no test run here (row 7: TypeScript vectors 10/10 when it was built).

93 selected test files:

| State | Files present | Pass | Fail | Files with a failure |
|---|---|---|---|---|
| unpatched | 90 | 495 | 64 | 27 |
| stage 1 | 92 | 505 | 64 | 27 |
| stage 1 and 2 | 93 | 508 | 64 | 27 |

The stage 2 and batch runs still contained the capacity patch now taken out; they were not repeated. The runs used the tree from before 10:59, with the whole compliance patch in stage 2; the content of stage 1 plus 2 plus the live norm half is the same.

No test file has more failures after than before. The 64 failures are the same in all three states; I did not sort out which come from the copy (missing modules or files) and which are real.

The table's run lacked one package export (`@semio-tech/norm-js`). With it, rerun unpatched and with the whole batch: `wire-twins` 12425/0 and 12426/0, its drift case 1/0 both, both `en1998-shell` files 7/0 and 1/0 both.

## Warden tests, old against new

All 78 warden-related test files, original code against the repaired row 13: 373 pass, 36 fail in 16 files against 386 pass, 31 fail in 14 files. No file fails more with the patch; the 31 remaining failures exist today. Much of this is committed state (`loop`, `main` and `ensure-lock` equal HEAD). One regression of an earlier version of row 13 (`🌫️speculative-grant`, speculative marker dropped) was found by this comparison and is repaired (5/0).

## Warden (rows 13 and 14)

### Going live loads more than row 13

The running warden (pid 15030, digest `66ddd83ce7b07189`, started 20 December 14:55) never took over a later change: its source inventory names `disk-watermark/.../directory-count/🟦️.ts`, which does not exist, the digest throws and the loop swallowed it. So the new warden brings every warden change since then. Compared with commit `cb12bded8d00` (20 December 04:04). The running code is an uncommitted state between that commit and today, so part of this list may already be running.

| Change | Effect on running builds | Stricter? |
|---|---|---|
| Cancel limit of a wrapped run is its booking (row 13) | A 1,700 MB run is no longer cancelled as if it had booked 1,024 | no |
| Guard, danger and resume lines | Same as the running warden publishes: 1,638 / 819 / 2,457 MB | no |
| "Memory is low" line: from the free-memory floor, 20 % to 15 % (3,277 to 2,458 MB) | Pressure is declared later | no |
| Capacity floor 20 % to 15 % | Collector danger is reported later | no |
| Victim choice and cancel rules (`memory-safety`) | unchanged | no |
| Grant with an unknown footprint keeps its whole reservation | Fewer cancellations | no |
| Serving discount: from 5 min, resident plus 256 MB, shared between copies | Admission of resident services only | admission only |
| Front doors of native read queries (`serve list/logs/status/wait`) | Not counted as unadmitted trees | no |
| Handover, lock, pressure checkpoint version 2, birth matching of processes | Warden internals; a successor takes the lock only when armed | no |
| Sampling: mostly Linux parsing and typed errors | No darwin line in the changed hunks I searched; not reviewed line by line | not checked |

I found no stricter threshold, victim rule or limit. An earlier version of row 13 stopped marking speculative grants; the old-against-new test run caught it and it is fixed. That rests on reading the diffs, not on a run of the new warden on this host.

### Takeover does not happen by itself

The running warden starts its successor as `--handover <pid>`. Today's entry expects a JSON claim, rejects a bare pid and exits (tried against the function in a copy). After stage 1a it will log `handover failed ... candidate-exited` repeatedly and keep running its old code. It has to be ended once.

### Order for going live

1. Do not end pid 15030 before stage 1a is applied: with today's sources no new warden can start (the same digest throws at start).
2. `git apply --check tooling-slot-stage1a.patch`, then `git apply`.
3. Check the digest is computable: `bun test "./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🧬️source-inventory/🟦️.test.ts"` (3 pass).
4. Confirm the pid is still the warden (`ps -p 15030 -o command=` shows `⌨️main/🟦️.ts --handover`), then `kill -TERM 15030`. It resumes everything it suspended and removes its lock.
5. The next admitted run starts a new one (the gate and the test-file runner call the ensure function). If `warden/lock.json` has no new pid after a minute, run any small `repo test-file`.

Between steps 4 and 5 no warden guards the host, normally for seconds. Do it in a calm moment.

### Seeing that the new code runs

All under `~/Library/Caches/semio/host-capacity/warden/`:

- `lock.json` and `state.json` show a new pid.
- `state.json` `code` equals what `hostWardenCodeDigestV1()` returns for the live tree, and is not `66ddd83ce7b07189`.
- `state.json` `grants.megabytes` equals the sum of the booked megabytes, also for runs older than 5 minutes.
- Newly written `pressure-checkpoint-*.json` files have `"version": 2`.
- `warden.log` has no `sources unreadable` line. `handover-status.json` keeps the old `source-unavailable` record until the next takeover; go by its time.

### Way back

- Emergency brake, immediate: write `observe` into `warden/mode`. The warden keeps reporting and cancels nothing. Remove the file to enforce again.
- Undo only the booking rule: `git apply warden-booked-limit-rollback.patch` (after stage 1a; keeps the inventory repair and the report, so the new warden takes the change over by itself).
- Do not use `tooling-slot-stage1a.reverse.patch` for the warden alone: it restores the missing inventory entry, which freezes the running warden and stops any new one from starting. If all of stage 1a has to be reversed, re-apply the schema change of row 13 afterwards.
- The exact code pid 15030 runs today cannot be restored from files; it was never committed.

### Row 14

A wrapped `capacity run --memory` was never measured when it teaches no class. It is now measured like any other run, so admission may charge it by what it uses (elastic, settled, idle) while the cancel limit stays the booking. A run with a live child is not an orphaned empty grant, so the idle release should not retire it; not verified by a run. The Rust parses but is not compiled; its test is `🎫️gate/🚪️selection/🧪️tests/retained-measured.rs`, with its numbers in the vector of row 13.

## Walk snapshots (row 15)

Cause: `close()` of the walk farm removed `semio-walk-image-*` only once every child had emitted `close`, which never happens when the parent is exiting (its `exit` hook calls `close()`); a parent that ended without `close()` or was killed never removed it.

Now: `close()` removes it at once; the exit of the parent removes whatever is left; the directory name carries the parent pid and the next launch removes those of processes that are gone (the only path after a kill).

Tests (`🏭️walk-farm/🧪️tests/🪆️captured`): 8 pass with the fix; the suite does not load against the old module. One older assertion expected a refusal that neither the code nor its docstring has, and failed before this change; it now expects the documented start from files. Not checked on Windows. Directories without a pid in their name, left by the old code, are not swept.

## Cache-gc command (row 17)

The live `⌨️command/🟦️.ts` is a fork. Until commit `53df9fd9c7c0` (15 December) the command used image readers, image selection and an orphan-image sweep; the commit of 17 December moved to directory readers. Live is a copy from before that, with newer work on top. Merge: three-way on `d9a463a0f42c` against `f7277870b18d`, then the removals of live judged one by one.

| Live removed from the committed side | Judged | In the merge |
|---|---|---|
| Directory shared reader (dedupe, census, dependencies) replaced by the image reader | lost: the newer sidecar, runner, leased-files and invocation code use the directory lease | directory reader |
| `machinePathV1` for the dedupe partition | lost | restored |
| `orphanStateRootLineV1` replaced by inline texts without the consumers | lost | restored |
| `retirePublishedOutputsV1`, its `leaseDirectory` argument | lost (never in live) | restored; skipped for an exact-lane run |
| `missingBefore` | lost | through `verifyToolsAroundGcV1` |
| State-root sweep on every `gc`; live only on a whole `gc` | undecided | live kept |
| `nativeStatfsSyncV1` import | unused | stays removed |

Kept from live: exact Cargo lane (`--cargo-image`, `--cargo-lane`), checkout stages, `cacheSelectedImagesV1` (its test is committed), orphan-image sweep (its module is committed). Whether the last two are still wanted after the move to directories is not settled.

All 52 TypeScript test files of the folder, one at a time (no Rust, no Python-only tests, no real collection):

| Command | Pass | Fail |
|---|---|---|
| live | 227 | 31 |
| `f7277870b18d` | 229 | 34 |
| merge and baseline fix | 239 | 30 |

No failure is new. `published-outputs` goes from 0 to 5 passes. The remaining failures include exports that exist in no committed file (`guardedCacheUnlinkV1`, `cacheImageRetirementModeV1`, `nativeUndeclaredHolderV1`, `readCacheSupersedeManifestV1`).

One effect outside the folder: the law `⚖️laws/👓️image-lease-readers` fails before and after; in this command it flags 5 calls today and 7 with the merge, because it does not know the directory reader. The law was not changed.

## Reach of 1a and breakages found

`publication-reach-and-silent-loss-2026-12-22.md`.

## Possible silent losses elsewhere

`silent-loss-candidates-2026-12-22.md`: 73 files under `🦑️repo` are older than their last commit and differ from HEAD (4,134 lines of HEAD missing, 20,099 added), and 1 committed file is missing. Content is compared with the HEAD blob; `git diff HEAD` is misleading here because the shared index is stale. Besides the cache-gc command, patch files of 1b are on the list: the replica `🟦️.ts` (191 lines missing) and sealed and test-file files. Only `🦑️repo` was searched.

