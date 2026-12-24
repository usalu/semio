# 🪙️ Admission reserves resident peaks, not owned memory (2026-12-23)

Status: confirmed by measurement. Only the contract is written (`owned-peak-stage1.patch`); the measurement and the admission are **not** changed. Nothing was applied.

## Which number is stored and used

All paths below `🧰️framework/`. `A` = `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission`, `B` = `🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🦀️.rs`.

| What | Where |
|---|---|
| Unix: `wait4` `ru_maxrss` of `rustc`, which includes its reaped linker (×1024 on Linux) | `A/🦀️.rs:420-427` |
| Windows: `PeakWorkingSetSize` of `rustc` only, **the linker is not counted at all** | `A/🦀️.rs:437-439` |
| Sent as `peakRssBytes` | `A/🦀️.rs:1231` |
| Stored in `units-*.jsonl` | `B:1018` (row type `B:271`) |
| Prediction: 1.15 × p95 of the stored values | `B:56-60`, called `B:693-696` |
| Live sample (`phys_footprint`) of the `rustc` process only, never the linker | `A/🦀️.rs:396-398`, `:1145` |
| Unit ceiling also judges the resident peak | `⚡️caching/🦀️cargo/🗃️unit-cache/📜️core.ts:442` |

The waits reproduce exactly: `editor-scene-tests` has stored values of 389 and 5691 million bytes, and 1.15 × p95 is 5951 MB; `editor-layer-tests` gives 7023 MB.

## Measurement (`/usr/bin/time -l` on `ld`)

| Link | Peak resident | Peak footprint |
|---|---|---|
| `raster-flatten-tests` closure (682 rlibs, 3.7 GiB), with the root symbols of a real test program | 4.30 GiB (telemetry of the real unit: 4.41) | **2.02 GiB (47 %)** |
| `raster-examples` closure, short names, complete | 1.94 GiB | 1.13 GiB (58 %) |
| 66 rlibs, complete | 0.84 GiB | 0.34 GiB (40 %) |

Swap did not grow during the first link (1803 MB before, 1787 MB after; 20 samples, 20 s).

Limit: the large link ended with 703 undefined symbols (the lane's rlibs are of mixed age) after loading all inputs, so it never wrote its output. Its relink with stubs was queued for the 2560 MB it needs and was not admitted in time. The footprint of a complete large link may be higher.

With "footprint + 25 % of the rest" that link is charged 2.59 GiB, and admitted at 2.98 GiB instead of 4.94 GiB. For `scene` and `layer` this suggests 3 to 3.6 GiB instead of 5.8 and 6.9 (extrapolated, not measured).

## `owned-peak-stage1.patch` (contract and tests only)

`A/📒️learned-peaks`: policy value `mappedShareBasisPoints: 2500`, the function `chargedPeakBytesV1`, a fixture with the measured pairs and a test with SQLite as oracle. An unmeasured row gives `null`: it is never derived from its resident peak. 3 tests pass on a clone (the new one and the two existing ones); it applies to the live tree, and both edited files equal those on g1-server. **It changes no behaviour.**

## Stage 2 (not written: Rust that cannot be compiled in this window)

1. **Measure the tree.** `A/🦀️.rs`: the sampling thread (`:1145`) sums over `rustc` and its descendants. macOS: `proc_listchildpids`, then `proc_pid_rusage` flavor 4, field `ri_lifetime_max_phys_footprint` (a link lasts seconds, so a current value would miss the peak). Linux: `RssAnon + RssShmem` of `/proc/<pid>/status`. Windows: a job object's `PeakProcessMemoryUsed`, which also counts the linker for the first time.
2. **Report and store.** `peakOwnedBytes` in the `done` message (`:1231`), in `Done` (`B:516`) and in `Observation` (`B:271`), required in `ObservationV1`, 0 when no sample arrived.
3. **Predict** from the charged value (`B:56-60`, `B:693`, and the TypeScript twin in `A/🟦️.ts:1036`). The unit ceiling judges the same value.
4. **One large link at a time stays.** Today `heavy` covers only carved units (`B:701`, `B:183-188`). A unit whose stored resident peak is above a policy value must be heavy too, or the lower charge lets two large links run together and swap.
5. **Stored values are measured again.** Rows without `peakOwnedBytes` count as the older shape and are dropped, as `olderObservationShapeV1` already does. The peak hints (`cargo-peak-hints`, `"version":1`) need version 2 and the offload memo (`gate-peaks-tree`) a new directory, or the cold path reads the old resident numbers back. Until a unit is measured, it is admitted with the cold estimate.

## The interactive service (pid 92481): no change needed

The shrinking exists and works. The service declared `servingSinceMs`, and `memory.serving` charges `max(512, 1.5 × observed)` after 60 s. `repo capacity status --json --charges` at 18:26: reserved 1536, **committed 512**, observed 315, not yet resident 197. It never charged the other 1 GB. What misleads: the status line prints the reservation, and the waiting estimate names the service ("starts after graph-service"). The 4765 MB "reserved but not yet resident" seen then came from the running builds. Possible small fix, not written: print the charged value in the status line.

Code: `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts:487-501` and `💳️charge/🦀️.rs`, `🧗️ladder/🦀️.rs:63-69`; values in `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json`.

## Stage 2: `owned-peak-stage2.patch` (includes stage 1; apply instead of it)

Written in the copy `/private/tmp/op1`. 18 files; applies to the live tree; every file equalled g1-server's when compared. Nothing applied.

| Point | What the patch does |
|---|---|
| 1. Measure the tree | New `🎟️admission/🌳️owned-peak`: samples `rustc` and all descendants every 100 ms. macOS: `proc_listchildpids` + `proc_pid_rusage` v4, lifetime maximum footprint. Linux: `RssAnon + RssShmem + VmSwap` from `/proc`. Windows: job object, `PeakJobMemoryUsed`, never below today's value. A measurement counts only if a sample saw one process at 80 % of the reaped resident peak; else 0 = unmeasured = old, higher charge. |
| 2. Old values dropped | New ledger `tree-units-<os>-<arch>.jsonl`, so old and new tool never read each other's rows. `cargo-peak-hints` record version 2. A unit without a row gets today's cold estimate and counts as large if it is a final link. The authored `unitPeakClasses` stay (higher, so careful). |
| 3. One large link | `heavy` = carved, or predicted **resident** peak at or above 1.5 GiB, or an unmeasured final link. Serialized inside a broker as before, and across all brokers of the machine by a file lock `large-link.lock` in the capacity directory, held while one runs. |
| 4. Brake | Floor, swap ceiling, warden untouched. The live charge sent to the broker now includes the linker, so the brake sees more than before. |
| 5. Tests | Charged formula against the shared fixture; large rule; two large links serialized within and across brokers; a too small stored value is overtaken by the live charge and replaced; old ledger not read; coverage vectors; tree sample of a real child; hint fixture. |
| Protocol | `peakOwnedBytes` is a new optional field of the `done` report; the admission protocol digest changes (manifest and vector updated). |

Deliberately unchanged: the TypeScript broker (it accepts the field and keeps charging the resident peak, so it needs no lock), the unit ceiling, and the thread and offload memos (`unit-cache`), which all still use the resident peak.

### Checked

- `owned-peak` compiled alone with `rustc` on macOS: its 3 tests pass, including a real child process.
- TypeScript on the copy: charged estimate and observation 2 pass, admission protocol 18 pass.
- `rustfmt` parses all changed Rust files.
- **Not compiled: the broker, the wrapper, the hint module and their tests.** `repo capacity run` for the three crates waited or was refused from 18:40 on; the host could give 370 to 1000 MB above its floor.
- **Not compiled anywhere: the Linux and Windows branches** (no standard library for those targets here).
- **No trial link with the new tool**: it needs the `repo` binary built from the copy, and `raster-editor-scene-tests` built from r2.

### Before it goes live

1. `cargo test -p semio-framework-repo-cargo-broker -p semio-framework-repo-compiler-scheduler -p semio-framework-capacity-run-request --lib` on the copy (or a fleet machine with memory), and the other tests of `host-capacity` that read peak hints.
2. A Linux and a Windows build of the wrapper.
3. The trial link: build `repo` from the copy, run `raster-editor-scene-tests` with it while no other group links, and compare the recorded `peakOwnedBytes` with `/usr/bin/time -l`.

### Claims and history

No claim on these files at 19:00 (`repo claim list`); claim them right before applying. The broker was last changed on this machine on 2026-12-23 09:45; the replica offers no author per file. Its design notes are in ticket `26/12/06/REPO-RUST-CONTROL-PLANE-END-TO-END`.

### How the tool gets replaced, and old machines

Two parts change:
1. **Sealed TypeScript snapshot** (admission schema, protocol, capacity policy): commands keep running the promoted snapshot until someone runs `SEMIO_REPO_SEAL=promote bun repo`.
2. **Native `repo` binary** (broker, wrapper, hints): each machine reinstalls it on its own when it sees changed sources, at a quiet moment and only if capacity is free (`~/.local/share/semio/repo/reinstall.log`; exit 75 means "try later"). Running sessions keep the old binary until they end.

Order: apply in one quiet step, run the tests, promote the snapshot at once (the new wrapper declares the new protocol, and a TypeScript broker of the old snapshot refuses it with "protocol differs"), then let the binary reinstall, and check `repo` on this machine before the fleet gets the files. Note that saving into the shared tree replicates immediately, so "apply" is "publish to every machine".

While versions are mixed:
- Each version reads its own ledger and hint format; nothing is corrupted. Old and new binaries overwrite each other's hint files, which only costs a re-measurement.
- **Old binaries ignore the lock.** On one machine, a new-binary large link (charged lower) can run beside an old-binary large link (charged resident). Apply when no builds are running, and end old sessions.
- A machine whose reinstall keeps failing for lack of memory stays on the old behaviour, which is the careful one.

## First compile and test run of stage 2 (2026-12-23, evening, copy `/private/tmp/op1`)

`check --all-targets` of the three tool crates is clean after one missed test literal. Tests: `compiler-scheduler` 40 of 40; `capacity-run-request` 23 of 24; broker 44 of 57. The patch file now holds the two test fixes (the literal; distinct end times in one of the new tests), **not rerun**.

The 14 failures, sorted by reading (no baseline run yet; `/private/tmp/op0` is an unpatched copy for it):

| Failing test | Relation to the patch |
|---|---|
| broker `large::a_stored_value_that_is_too_small…` | **Ours.** A bug in the new test: both `done` reports had the same end time, and the ledger identifies a row by key and time. Fixed. |
| broker, nine `growing::…` | Run through changed code (their unit is now large and takes the lock, in a directory of its own). The failing assertion demands `progress` or `growing` on a queued line; the broker writes neither, on lines the patch does not touch. Judged older than the patch, not proven. |
| broker `the_embedded_admission_subset…` | Not ours, proven: the only difference is `available.description`, the same on the unpatched files. |
| broker `warden::cold_bootstrap…` | Cannot be affected: module and vector file untouched. |
| broker `attempt::…exact_owned_wrapper_birth` | Cannot be affected: the attempt module is untouched and the test starts no broker. |
| `capacity-run-request` `the_offloaded_grant_matches_the_portable_cases` | Cannot be affected: a `localUnitMegabytes` field in grant code the patch does not touch (only the hint record version changed in that schema). |

## Silent exit 1 of the compiler wrapper (2026-12-23, patch `unit-cache-remote-relay.patch`, not live)

- **Stop it now:** `SEMIO_OFFLOAD=never`. `off` is no value of the variable (`never|distribute|finals|pin:<origin>`) and is silently read as `distribute`; `SEMIO_UNIT_CACHE_REMOTE=off` does not stop offload. `check-raster-crates.sh` line 18 exports `off`.
- **Cause (read, matches run 99807 and its events; not reproduced):** broker refuses a unit beyond its grant (75) → `settleRefusedUnitV1` offers it to the fleet → the remote answer (status, stdout, stderr) is returned as the outcome, but only the gate path writes remote messages to Cargo. Exit 1, no text; on success the artifact messages and cargo link names are lost. The remote compile result of run 99807 itself (what error `g1`'s worker reported) is therefore unknown.
- **Run 49363:** same silent form on three crates, their lane events are gone; same cause is likely, not proven.
- **Waiting time over:** `awaitBeyondHostV1` does fall back with a message; "0 s left" lines repeat while the unit is already compiling remotely. Now says so.
- **Other silent exit 1:** `📜️local.ts` / `🏁️local.ts` without `SEMIO_UNIT_CACHE_REMOTE=off`.
- **Why a `check` wanted more memory:** installed `repo` (built 12-22 11:21) predates commit fc3819f4fcdd (12-23 04:03), which separates the `metadata` unit key. 0 of 20278 recorded rows have it, so a check of `editor-session` takes 1.15 × p95 of its build/test rows (1564 MB → 1799 MB). Fixed in source; needs the tool rebuild of the stage 2 rollout.
- Checks: refused-unit and beyond-host TS tests pass on the copy (35 tests in all), core/script/local load; `git apply --check` on the live tree passes. No type check run.

## Rebuilding the installed `repo` (read only, nothing started; 12-23 late)

- Installed: generation `071845ab…` (12-22 11:21) below `~/.local/share/semio/repo/g/`, entry `~/.local/bin/repo` is a frozen dispatcher; `current.json` names the generation. Three generations are kept (`0244132f`, `b2386310`).
- Evidence that it lacks the check key: 0 of 20278 rows in `build-telemetry/units-darwin-arm64.jsonl` end in `|metadata`.
- Command: `repo run repo-mcp:install` (depends on `build`, release mode, queued in one machine-wide flight). `SEMIO_REPO_INSTALL_SOURCE=live|green|green-only|adopt|heal`; `green-only` takes a fleet release or refuses, never compiles.
- Published: store `/Volumes/semio-store/v1/fleet/green/darwin-arm64` newest 12-22 08:13 (g1-server), older than the installed one; `v1/native/darwin-aarch64` has a promoted record of 12-22 18:49 (`…fb1d489bee6b1ff4`), contents to be checked.
- A failed night of installs is in `~/.local/share/semio/repo/reinstall-run.log`: exit 75 (memory), five retries.

### Result (supersedes the open points above)

- **No takeover.** All published releases are older than the installed one: newest green 12-22 08:13 (and withdrawn as native), promoted native `fb1d489…` built 12-21 06:32. The installed one was built here (its receipt has no `adopted`).
- **Command:** `SEMIO_REPO_INSTALL_SOURCE=live repo run repo-mcp:install`. Do not leave the source to a green one (`green`, `heal`, `adopt`): that may take an older release.
- **What it builds:** release build of the native `repo` and its dispatcher from a frozen capture of the live tree (waits for 20 s quiet), with everyone's unfinished edits; no released state. A compile error installs nothing. A worker publishes nothing and stages no daemon.
- **Cost:** admission 2048 MB per step (2 jobs, 2204 MB seen in `reinstall.log`). Duration and real peak: not measured.
- **Running builds:** they keep their generation (held by a lock); later `repo` calls through PATH get the new one, so one long build can mix both. Run it between raster builds.
- **Way back:** no rollback command found, and retirement removes an unreferenced, unused generation older than 600 s. So copy `g/071845ab…` aside first; go back by running that `repo` by path with `SEMIO_REPO_SELF_REINSTALL=off`. Making it the installed one again would mean editing installation records by hand (not supported).
- **Check afterwards:** a `check` records a key ending in `|metadata`, and its reservation is no longer the build's.
- Trial-link tool build from the copy (my queued background task) stopped by me, nothing running.
- `unit-cache-remote-relay.patch` regenerated: an unknown `SEMIO_OFFLOAD` value is now refused with the valid ones (EN/DE). Offload tests on the copy: 63 pass, 1 fails on the live tree too (`/deadline/wasmLinkedFloorMilliseconds is not allowed`).
