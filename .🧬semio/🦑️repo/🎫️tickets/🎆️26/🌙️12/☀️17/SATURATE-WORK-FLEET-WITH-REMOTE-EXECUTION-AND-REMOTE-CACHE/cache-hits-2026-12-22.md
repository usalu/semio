# 🎯️ Remote cache: hit rate and server CPU (2026-12-22, fleet-cache-hits)

## State at 23:05

Nothing of this work is live. A landing freeze holds until 2026-12-23 09:30 (the first `repo land` of unit-key was cancelled while still in its gates and applied nothing). No source file in the live tree was edited and this session restarted no server. There is therefore **no after window**.

One live change was made before the freeze: 9 `index.snapshot.jsonl.*.tmp` files (about 900 MB, dead writer pids, no process held them) were removed from the server store `.cache/b/p/m/fleet/cache-server/v1/.retention` (981 MB → 122 MB). The store was not otherwise touched. The server changed pid at about 22:23 (74246 → 67145) without this session doing it.

## Figures (before)

Fleet counters, last 1 h:

| Counter | 22:22 | 23:02 |
|---|---|---|
| ac.hit | 60 346 | 55 596 |
| ac.miss | 81 474 | 54 196 |
| of which new / evicted / stale | 58 607 / 18 449 / 4 420 | 43 396 / 9 019 / 1 781 |
| cas.hit / cas.miss | 4 722 716 / 186 523 | 2 938 334 / 110 535 |
| refused | 1 051 | 1 942 |

The change between the two columns is not from this work (nothing is live); it shows how much the hourly figures move with fleet activity, so a later after window needs several hours and should compare ratios, not counts.

Server CPU (process and children): 0.47 cores 22:22–22:25 (old pid, 3 min), 0.62 cores 22:26–23:02 (new pid, 36 min); RSS 500 → 1314 MiB. Over its first 61 min the old pid had used 69 CPU-minutes (1.13 cores). Hub load 40–75, swap nearly full.

## Prepared, waiting for the landing window

Durable copies in `~/.local/share/semio/cache-hits/` (stage folders for `repo land`, plus the patch scripts). Land in this order:

| # | Command | Content | Verified |
|---|---|---|---|
| 1 | `repo land <dir>/stage-unitkey --language=en` | unit-key, 23 files; `core.ts`, `script.ts`, remap merged by hand onto newer live edits | bases equal live; gate check passed the overlay only |
| 2 | `repo land <dir>/stage-cutoff --language=en` | `-C lto=off` no longer refuses the interface identity | cutoff and eligibility tests 38 pass with unit-key applied |
| 3 | `repo land <dir>/stage-compress --language=en` | lease batch 1 + store compression + snapshot leftover sweep | scratch clone, see below |
| 4 | at least 15 min later, after `POST http://192.168.178.70:6094/semio/v1/leases` answers 401/403 (404 = old server): `repo land <dir>/stage-leases2 --language=en` | lease batch 2, server file merged onto compression (no conflicts) | leases 6, admission 4, packed 9 pass |

`stage-leases2` records the bases that `stage-compress` produces, so it is refused until step 3 is live. If live moved on meanwhile, add `--rebase` (a conflict still refuses). The leases README recommends batch 2 after the 23 Dec native capture and a repeat of the tests on a quiet machine.

Not verified: TypeScript type check and the Rust check of `🪦️reclaim/🦀️.rs` (both are land gates); the lease `cas-recovery` test (needs modules outside the scratch clone).

## Compression

`🗄️cas/🗜️packed`: objects of 4096 bytes or more are stored as `<digest>.z` (magic `SCZ1`, logical size, raw deflate level 1) when that saves at least 10 %. Clients see the digest and size of the content. Existing objects stay raw. A damaged packed object is removed and reads as a miss. Collector, guard, pins, holders and reclaim (TypeScript and Rust) count and remove both forms. Vectors and a Python oracle are in its `🧪️tests`.

Measured read-only on the hub content store (`cache-hits-compression-ratio.py`, 1500 objects): **4.68-fold** over all objects (26.5 GiB pool), **4.46-fold** over the last hour's objects; CPU about 5–10 ms per MiB. The earlier estimate was 5.6-fold, so the retention gain will be smaller than the calculated 2.5 h (scaled: about 2 h; not measurable until live).

Hand-over and rollback: the sidecar starts the successor after the source change and the predecessor serves until the successor listens. `repo land rollback <id>` restores the files; old code sees packed objects as missing, so it rebuilds them and never serves wrong data. The store is not wiped or converted.

## Cutoff test

Root cause: `interfaceEligibilityV1` refused every `-C lto=…`, including the `-C lto=off` Cargo passes, so no library got an interface identity and every body edit made its dependants miss. This probably costs hits fleet-wide; the size of the effect is not measured. `lto=off|no|n|false` now stays eligible; `lto`, `lto=thin` and `lto=fat` stay refused.

## Test results of the compression change (scratch clone against an unchanged control)

Two real regressions were found and fixed (tests that assumed raw objects or compressible payloads; the packed lookup now uses `stat`). Red with and without the change, so not caused by it: `📊️status-contract`, `📌️pins`, `📌️pins/🚧️bounded`, `📒️ledger/🤫️idle-compact`, `📋️status` (3), `🌊️volume-relief`. `⏱️lag` timed out with the change; the leases README lists it as red on old code, not rechecked here.

## Follow-ups

- Land the four stages after 09:30, then measure hits, misses, evictions and CPU over several hours.
- The red tests above.
- `/Users/ueli/.l/3f08/warm-0.lock` holds the pid of this session's cancelled landing.
- `repo land check` did not end on SIGTERM and needed SIGKILL.

## `repo land check` results (23:05 to 23:50)

No check is complete: **type check, Rust check and the declared tests have not run for any stage.** Each run stopped at the type check gate, because no fleet worker was eligible (`no-idle-machine`, 0 eligible of 17 or 18) and the gate would have run on the hub. `cache-hits-land-check.py` ends the process tree at that point.

| Stage | lock-sync | debug-lines | dangling-imports | limits | typecheck, rust, tests |
|---|---|---|---|---|---|
| stage-unitkey | failed (tool defect) | passed | failed, fixed in the stage, not rechecked | passed | not run |
| stage-cutoff | failed (tool defect) | passed | passed | passed | not run |
| stage-compress | failed (tool defect) | passed | passed | passed | not run |
| stage-check-leases2 (compress + batch 2, for checking only) | failed (tool defect) | passed | passed | passed | not run |

The affected-test selection is refused for these changesets (211 to 679 files, maximum 64), so a land runs only the declared tests.

### Found and fixed in stages

- **lock-sync fails for any changeset.** The overlay copies only top-level manifests of the folders outside the cloned roots, so the gate finds the nested `package.json` files missing and calls three scope locks stale; the live tree has none stale. This also affects the install A rollout if it lands through `repo land`. Fix: `stage-landfix` (its new test passes). Blocker reported (`g1-server-1322`). A landing takes its tool code from the live tree, so `stage-landfix` itself meets this gate; whoever lands it needs a way past that one gate, which I have not found or tried.
- **stage-unitkey, dangling-imports:** `🛰️fleet/📌️pin-plan/🧪️tests` reads `uploader.pinMaximumBytes`, which the live schema lacks (red on live already). The stage now adds it as 8 GiB. That value is my choice; nothing but the test reads it. The schema test passes; the two oracle tests could not start in the scratch clone (no Python found).
- **SIGTERM ignored:** the command only sets an abort flag. Gate steps that compute synchronously never yield to the event loop, so the signal is not handled. Fix: `stage-landsignal` yields before every gate; its test is red without and green with the change. It only bounds the delay to the current step: one long synchronous step still delays the stop, and I did not identify which step held the process for over 70 s.

`stage-landfix` and `stage-landsignal` both change `🚉️land/🧪️tests/🟦️.ts`; land the second with `--rebase`. Three tests of that file are red with and without my changes (type error refusal, two JSON file checks).

### To repeat

`python3 cache-hits-land-check.py ~/.local/share/semio/cache-hits/<stage> <log>` when the fleet has an eligible worker. Each attempt first rebuilds the overlay on the hub (3 to 7 minutes) because the previous kill invalidates it.

## 23 December: lock-sync route, batch dry run, spool pin

- **`repo land batch --dry-run` is not a dry run.** `🧺️batch/🟦️.ts` never reads the flag and applies the stages. Found by reading the source; never run. Fix in `stage-landdryrun` (test on a scratch root: red before, green after, live files, locks and landings log unchanged). Blocker `g1-server-1328`.
- **Unchanged files cannot take `stage-landfix` through lock-sync.** `landChangesetV1` drops every staged file whose content equals its base (`🚉️land/🟦️.ts`, line 205), so checking the nested `package.json` files out into the stage adds nothing to the overlay (confirmed: the changeset still has two entries).
- **The fix itself is sufficient:** on the current overlay 10 of 333 lock inputs are missing and three scopes read stale; after the fixed step 0 are missing and 0 are stale, as on live.
- **Legitimate way in, staged (replaces the earlier hand-edit proposal):** `landBuildOverlayV1` (`🪟️overlay/🟦️.ts`, lines 396-397) copies the `overlay.inputs` of a *staged* land policy into the overlay with the live code. `stage-landfix` now also changes `🚉️land/🔣️.json`, adding the 10 missing `package.json` files to `overlay.inputs`. Verified without an overlay: the live code reads the staged policy and copies all 10 (10 of 10). Not yet verified: the lock-sync gate result of an actual `repo land check`, which waits for a quiet hub. The 10 entries are redundant once the fixed overlay step is live and can be removed by a later landing; no hand edit and no skipped gate.
- **`pinMaximumBytes` belongs to a half-present fix of 15 December** (note `cas-unit-spool-pin-dec15.md`, ticket `26/09/01/SOURCING-END-TO-END`): the unit upload queue pinned 35 GiB of a 45 GiB store because the pin was bounded only by job count. Live holds the rule (`🛰️fleet/📌️pin-plan`) and its tests, but the uploader does not call it and the schema lacks the value, so the pin is unbounded by bytes today. How it was lost is not established. I took my value out of `stage-unitkey` and restored the documented fix (8 GiB, expiry by job age) in its own stage, `stage-spoolpin`. The pin-plan schema test is red before and green after; the existing uploader pin test stays green. No new test drives the byte bound through the uploader, and after compression a blob present only packed would count as 0 bytes.
- **`stage-unitkey` is now stacked on `stage-spoolpin`** for the schema and the uploader, and `stage-landsignal` on `stage-landfix` for the land test file. Without the spool pin stage, unit-key fails the dangling-imports gate (red test on live, stated cause above).
- **Landing order:** landfix (with its declared inputs), serving-fix, held-pass, then landsignal, landdryrun, spoolpin, unitkey, cutoff, compress, leases2 (`--rebase` for landdryrun).

### Combined check, 23 December 00:14–00:59

- `repo land check` on one combined stage (61 files): **no verdict**. Memory pressure left `normal` at 00:22 and the run was stopped at the lock-sync gate. No type check and no Rust check ran.
- Dangling-imports, run directly on the combined overlay: imports, missing JSON and JSON reach all clean. Lock-sync: stale on the overlay only (the known defect), clean on live.
- Declared tests (34 files, one at a time in a scratch clone): 20 green on the first pass; 8 cut off by memory pressure (**not rerun**: `🏃️process/📦️artifacts/🏗️native-build/🧪️tests/🟦️.ts`, `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🧪️tests/🟦️.ts`, `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🧪️tests/🟦️.ts`, `⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🕵️leaks/🟦️.ts`, `⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🟦️.ts`, `🏗️build/🌐️remote-cache/🧪️tests/🟦️.ts`, `🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/🎯️determinism/🟦️.ts`, `🏗️build/🌐️remote-execution/🧪️tests/🟦️.ts`); the red ones also fail on unchanged code, except two content-client tests in `🗄️cas/🧪️tests` that still expected per-blob marking. Updated to the one-request lease protocol in `stage-leases2`; that file then passed 78 of 78. The uploader test file showed 14 pass, 1 fail, with its control cut off: **unexplained**.
- Stage `stage-check-all` is built by `cache-hits-combine-stages.py` (it predates the two test updates; rebuild before reuse).
- 01:02: hub disk low; my scratch overlay clones removed. No further check or overlay until the coordinator allows it.

## 23 December, later: packed bytes in the pin limit, landing order

- `stage-spoolpin` now counts what each object takes on disk, raw or packed (it looked only at the raw path, so packed objects counted 0). New test through the uploader, three units with one packed, byte bound exactly at and one byte below the first two: red with the raw-only lookup, green with the fix (15 of 16 in that file; the sixteenth, `detached upload worker starts in the cache root`, fails on unchanged code too and explains the earlier unexplained failure). The drain takes an optional `pinMaximumBytes` for this test; default is the policy value.
- It imports the packed store module, so **`stage-spoolpin` now lands after `stage-compress`**. `stage-unitkey` is re-stacked on it.

Dependencies (bases against live and other stages, plus every named relative import; `cache-hits-stage-dependencies.py`). No base is stale, and no file overlaps the serving-fix or held-pass stages.

| Stage | Needs first |
|---|---|
| `compress` (with lease batch 1) | nothing of mine |
| `cutoff` | nothing |
| `leases2` | `compress` (server and CAS test bases); at least 15 minutes later |
| `spoolpin` | `compress` (import) |
| `unitkey` | `spoolpin` (uploader and schema bases) |

**Order:** `landfix`, serving-fix, held-pass, **`compress`**, then `spoolpin`, `unitkey`, `cutoff`, then `leases2`; `landsignal` and `landdryrun` whenever convenient after `landfix` (`--rebase` for `landdryrun`). Compression needs no new stage.

## 23 December 01:44–01:49: check of `stage-landfix`

- **lock-sync passed** (0.43 s) through the live gate, with the overlay completed by the staged `overlay.inputs`. debug-lines, dangling-imports and limits passed as well.
- **typecheck: no verdict.** No fleet worker could take it (17 workers, 0 eligible); the local fallback drove the memory guard to `danger` and the check was stopped at 01:49:46. The declared tests (6 files sent to the fleet) returned nothing before that. The land tests had passed in the scratch clone before, apart from three cases that fail on unchanged code too.
- Consequence for landing: `repo land` of `stage-landfix` needs a type check of 2 files to succeed, so it needs an eligible worker or a hub with more free memory than tonight.

## 23 December, night: patient type check and bounded queueing

- **Driver** `cache-hits-patient-typecheck.ts`: the gate's remote port, worker only, no overlay on the hub, one request at a time, queued up to 12 minutes per worker, stages taking turns, excluded workers, sealed first, ends 09:00. Verdicts and the learned `typecheck_*.peak` values go to `🗑️generated/cache-hits/typecheck.jsonl`.
- **Declared need** 3600 MB is the class default; 3171 MB measured is a lower bound (library-wide check). No few-file peak is known yet. Not lowered.
- **`stage-landqueue`** (lands directly after `stage-landfix`, whose policy it is stacked on): the remote port queues a gate on a worker for at most `gates.remote.queueSeconds` (600) from the gate's start, prints where it stands every poll (`remote.queued`, en and de), ends at once when cancelled and otherwise answers `queue-timeout`, so the gate runs on the hub. 0 keeps `if-idle` only. Test `🔮️predicted-wait` with vectors (accepted after waiting, cancelled, bound over): red before, 10 of 10 with the fleet-circuit tests after; the land tests touching fleet, remote, policy and texts: 8 of 8. Not type checked (in the driver's list) and not tried against a real queued worker. Effect to weigh: a landing may now spend up to 10 minutes queued before it runs a gate locally.
- **`stage-unitkey` is stale again**: `📜️core.ts`, `📜️script.ts` and the unit-cache schema changed live (claimed by lane `unit-memory`). It needs a rebase once that lane is done; the driver skips it.
- **Put-back requests** (coordinator's finding: a worker takes the gate, its memory gate refuses, the scheduler puts it back, and the client's separate `requeue` limit ended it): `stage-landqueue` and the driver now give queue and requeue one bound of queued time. New cases "taken, refused, put back, taken again" and "put back for good": red before, green after.

## 23 December, 04:00 onwards: hub checks and the type check's real peak

- **`stage-landqueue` is HELD, must not land as it is**: it would queue a type check on a worker with a booking of 3600 MB, while the check needs over 10 GB. Useful again once the declared need is right or type checks are kept off 16 GB machines.
- **Type check peak** (physical footprint, sampled every 2 s on the hub): `stage-landfix` 10510 MB in one process (10962 MB tree); `serving-fix` 10241 MB (10729 MB). Filed as a blocker.
- **`stage-landfix`**: every gate passed (typecheck, suite-law, declared tests, lock-sync).
- **`serving-fix`**: typecheck and suite-law passed; lock-sync red as expected without landfix; tests red. The one file marked as caused by the stage failed to resolve `📡️replication/🧪️tests/🧪️history-load`, which another agent wrote during the check (not rerun yet).
- **Landing plan rule**: a full check takes about 20 minutes and other agents keep editing, so a red test that comes from files outside the stage means **repeat**, not fix. Seen at 04:19: `📡️replication/🧪️tests/🧪️history-load` and its importer arrived live during the `serving-fix` check (neither is in that stage).

## Why a library type check needs 10 GB and `sidecar-lease` 590 MB

Read from the generated configurations and build info of the hub checks (nothing compiled for this):

| | `sidecar-lease` | `landfix` (2 changed files) |
|---|---|---|
| extends | root `tsconfig.json` | `📚️library/📦️packages/🟦️typescript/tsconfig.json` (adds `allowJs`, types bun + node) |
| root files | 2 | 33 (19 of them tests) |
| files in the program | 831 (193 of the repo) | 8630 (7800 of the repo) |
| peak | 590 MB, 40 s | 10510 MB, 186 s |

The difference is the **size of the program**, not the incremental state: the roots' imports pull 7800 repo files into one program (4348 under `📚️library`, 1738 under `🏃️process`). Starting points for a cheaper check: cut the import edges that drag the whole library into a few changed files (test modules loaded by `await import` from production files are typed too), or split the library into project references so unchanged parts are read as declarations. Not measured: how much `allowJs` adds.

## Overlay artefact `fixed.dir` (landing blocker, blocker g1-server-1341)

The overlay mirrors `.cache` three levels deep as links, except `materialized` files, which are copies. `.cache/b/t/fixed.dir` (the record of the directory partition) was a link; the storage laws want a regular single-link file, so `🚢️fleet-status/🧪️tests` went red for unrelated stages. A copy also keeps overlay writes away from the live record. **`stage-overlaypin`** adds `fixed.dir` to `materialized` (policy + law test with a Python `lstat` oracle); lands directly after `stage-landfix`. It makes the held `stage-landqueue` stale (same policy file).
- **Declared-need correction `stage-need`** (g1-server-1337): the cause was narrower than a stale default: declared and learned peaks above 8192 MB were discarded, so a 10.5 GB check fell back to 3600 MB. Now class `typecheck` 12288 MB (measured 10510), bounds up to 16384 MB (need rule and checkout-test `measured.maximumMegabytes`); vectors rewritten by their Python oracles. Effect: a library check is refused by 16 GB workers and runs on the hub; smaller programs are booked by their learned peak. A small program never measured is also kept off 16 GB machines until it has been.
- **`serving-fix` rerun 05:53-05:56: green** (`🏗️build/🧪️tests`, 5 pass, 0 fail). Its red test was another agent's mid-check edit.
- **Type program doubled by the overlay** (found by the fill-free-slots session): `🌎️hub` is a live link in the overlay, so its imports load a second copy of the library. Their fix `overlay-hub-stage` (hub becomes an overlay root) is merged with `stage-landfix` and `stage-overlaypin` as `check-hub` for the program test and a peak measurement. `stage-need`'s 12288 MB is provisional until that measurement.
- **`compress` second check (05:56-07:08):** typecheck, rust, suite-law and declared tests passed; lock-sync red (waits for `landfix`).
- **The "14 crates fail on live too"** are the **wasm32** family of `repo-cli`, `cargo-unit-hashes`, `cargo-gc-once` and their graph (selection recomputed without building: touched `repo-cas-reclaim`, callers those three). Their **native** group passed with 0 failing crates on g1-m20. `repo-cache-custody` was not selected; the 14 names are not recorded anywhere (blocker g1-server-1343).
- **Overlay fix proof: not possible before landing.** `repo stage test` builds its overlay with the **live** land policy (`ports.policy??readLandPolicyV1()` in `🎭️stage-run`), so the staged `materialized` entry never applied: `fixed.dir` stayed a link and the `sidecar-lease` test stayed red. Evidence for the fix is its law test (red without it, green with it; the two JSON-import tests of that file fail in both runs, not examined). **Landing plan:** land `stage-landfix`, then `stage-overlaypin`, then check `sidecar-lease`; its `fleet-status` red should then be gone. The same applies to `overlay-hub-stage`: its effect on the program size shows only after it is live, unless the check reads the staged policy.

## State of the packages at 07:30 (hub checks of 23 December; nothing landed)

| stage | typecheck | suite-law | tests | rust | note |
|---|---|---|---|---|---|
| `stage-landfix` | passed | passed | passed | - | every gate passed; lands first |
| `stage-overlaypin` | not run | not run | law test green | - | lands second |
| `serving-fix-stage` | passed | passed | red one rerun green | - | |
| `held-pass-stage` | passed | passed | passed | - | |
| `sidecar-lease-stage` | passed | passed | `fleet-status` red (overlay artefact) | - | after overlaypin |
| `stage-compress` | passed | passed | passed | passed (native) | |
| `stage-landqueue` | - | - | - | - | **held**, stale after overlaypin |
| `stage-need` | - | - | **not run** | - | provisional: remeasure after the hub-link fix |
| `check-hub` (hub-link fix) | not run | - | not run | - | peak not remeasured |
| `spoolpin`, `landdryrun`, `grant-program`, `cutoff`, `leases2` | not run | | | | checked by their own landing |
| `stage-unitkey` | - | - | - | - | stale, needs rebase |

Lock-sync is red in every check without `landfix`, as expected.
- **`check-hub` before the hub-link fix is live** (fill-free-slots session, read in the code, nothing run): `land check` also builds its overlay with the live policy (only `overlay.inputs` is taken from the staged one), so a peak from `check-hub` would still show the double load. Measure after the change is live, or build an overlay with `landBuildOverlayV1(…, readLandPolicyV1(<staged policy>))` and type check there. The same holds for `stage-overlaypin`.

## Landings, 23 December (state 13:07)

| Stage | Result | Rollback point |
|---|---|---|
| `stage-landfix` | landed 08:37 | `stage-landfix-20261223T073730-bcbff8` |
| `stage-overlaypin` | landed about 10:00 | `stage-overlaypin-20261223T090055-5bc7f5` |
| `sidecar-lease-stage` | landed 10:15; `fleet-power` and `fleet-host` restarted once (10:26), then stable | `sidecar-lease-stage-20261223T091550-360085` |
| hub-link fix (`cache-hits/stage-hublink`) | landed 11:24 | `overlay-hub-stage-20261223T102430-616843` |
| `held-proof-stage` | landed 12:28; watch by its session found nothing | `held-proof-stage-20261223T112832-4a93f1` |
| `missing-tool-stage` | landed 12:42 | `missing-tool-stage-20261223T114208-1f28a4` |
| `stage-compress` | 12:43 refused: one test red (`remote-cache serve … announces its address`), everything else green; retried 13:05 | - |
| `lock-dependents` (rebased copy) | 13:01 refused: type error in the stage (`gates/🟦️.ts:403`, `maximumRows`); sent back | - |

- Type check with `🌎️hub` as an overlay root: largest compiler process 4.3 to 6.1 GB resident over five land checks, against 9.7 GB for one check before the fix (10.5 GB physical footprint overnight). `stage-need` now books 7168 MB.
- The `compress` test is not caused by the stage: time to `listening` on an empty store at load 37 to 44 was 22.2, 12.7, 15.5 s on the live tree and 13.8, 17.1, 14.3 s on the staged tree; the test allows 20 s (`cache-hits-serve-timing.ts`, blocker `g1-server-1350`).
- The land Rust gate waits its whole 29-minute fleet deadline before it runs a group locally (blocker `g1-server-1348`).
- Mistake of mine: a `bun test` from an overnight check stayed alive from 02:36 to 10:30 at about 65 % of a core, because my stop pattern did not match it. Ended with its process group.

## Landings, 23 December (state 14:20)

| Stage | Result | Rollback point |
|---|---|---|
| `stage-compress` | landed 13:41 (25 files) with `SEMIO_LAND_RUST_REMOTE=never` | `stage-compress-20261223T124127-218955` |
| `lock-dependents` (rebased, fixed by its author) | landed 13:56 | `stage-lockdependents-rebased-20261223T125645-72306f` |
| `rust-wait-stage` | 14:09 refused: type error in its own test (`🏇️hedge/🟦️.ts:65`); sent back | - |
| `lock-refresh-1-stage` | 14:13 refused: 12 of 20 lock bases changed live; sent back | - |

- Cache server after `compress`: handed over at 13:47:51 without a failed 2 s health check; later health checks failed for about 9 s (13:55:50) and 13 s (13:56:04), same process. Its load profiles show write stalls over 5 s in 185 of 287 minutes on the old code (worst 65 s) and 16 of 21 on the new (worst 34 s); read and write p95 100 ms on both. Not new, not yet explained.
- With the fleet wait switched off, `compress`' Rust step took 418 s (2880 s before); the local groups are cached (92 s and 199 s against 619 s and 647 s).
