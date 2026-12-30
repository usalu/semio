# Why a restarted component build recompiled about 250 finished crates

## Cause

An offloaded compilation of `semio-os-store-durable-group-wire` records `# env-dep:SEMIO_COMPILER_RESOURCE_ROOT` without a value, because the remote worker does not have the variable. The build sets it. Cargo keeps a unit fresh only while every `env-dep` line equals its own environment, so the unit is dirty on the next Cargo run, and every unit that depends on it is rebuilt after it. The unit cache ignores this variable in its key (`environmentIgnored`), so the same file is also restored from the local and the fleet cache.

## Proven

- The stored dependency file of the unit (CAS object `2b39b6ad4eab…`, all three retained entries of key `012a17b00ce1…`) has the line without `=`. The file in the lane after the local compile has `=<lane>/semio-compiler-resources`.
- `u/x/g.jsonl` and `offload.jsonl`: `durable_group_wire` was compiled again at 13:37:55 and 13:41:30 (offloaded) and at 13:59:56. These compilations have no unit record, so the run reports showed its dependants as the first recompiled units "with no recompiled dependency". `engine_core` depends on it.
- The units recompiled in run 2 (277) and run 3 (297) all lie in its reverse dependency closure. Of the 674 wasm units of run 1, 367 lie outside it and none of them was recompiled.
- Run 3 compiled it locally because the content store answered 507 (`offload-local-fallback`), so its dependency file carried the value. Runs 4 (27 compiled units) and 5 (18) have no `semio_os_store_engine*` or `durable` unit.

## Fix

A unit whose dependency file tracks `SEMIO_COMPILER_RESOURCE_ROOT` is compiled in its own lane every time: an offloaded result is rejected, nothing is stored or shared, and its local dependency file is left as the compiler wrote it (`observesCompilerResourcesV1`). No other machine's value can reach Cargo, and the build provenance can read the observation files.

- `outputDeterminism` is version 4 (rule `resource-observing-units-local`), which retires the stored entries. The next build compiles each unit once instead of hitting the unit cache.
- About 64 units of the `flow` lane track the variable; they are no longer offloaded. With a fleet, an offload of such a unit is spent and discarded.
- Test: `🗃️unit-cache/🔏️key/🔗️sources/🧪️tests/🔭️observed-resources` (fixture, Python reading, one real `rustc` run through the wrapper).
- An earlier fix that dropped the `env-dep` line was replaced by this: it would have left the receipts without their observations.

## Observations in the build provenance (found while checking)

The component receipt of run `w9D08Oy` (1102 units) has `compilerResources: []`: the canonical dependency file dropped the observation files before the provenance read them. The runtime-discovery verification reads those rows, and they hold the only record of the directory listings the mutation derive makes. This predates the changes here. With the fix above, units compiled from now on keep them. **Not proven:** that a real build's receipt now carries them, and that the verification, which has had no such rows in wrapped builds, accepts them.

## Not proven

- Cargo's comparison of `env-dep` lines is taken from its documented behaviour and matches the run data; no Cargo build was started to replay it.
- The offloaded and the local compilation gave different `.rmeta` bytes for this unit (stored `fef602…`, local `370a33…`), which moved the key of `engine_core` from `68409a…` to `85f78a…`. Why is not known.
- `localInputKey` differs per run because it includes the extern digests. It does not influence Cargo freshness.
- The component built in the morning and rebuilt hours later (38 units reused) was not analysed.
- Observed on the side: the canonical dependency file also drops the proc-macro observation files, from which the native-build provenance collects compiler resources. Whether wrapped builds therefore publish receipts without them was not checked.

## Test runs

No red run: both attempts before the fix (`20261222T141154392Z-34616-56cwpq`, `20261222T143442436Z-98740-2k0yuq`) ended with exit 75 before any test ran (tool snapshot promotion still in flight).

## Components of one closure in one lane

- `planPoolAcquireV1`: `share` is `workspace` (checks and tests) or `owner` (component builds): the newest idle lane of the same owner, workspace, source origin and flavour, a held one included.
- **The idle lane was evictable.** A kin lane reserves the 3 GiB warm prior, a cold one about 9 GiB (component history), before it claims the lane, and a shortfall makes the native collector remove idle lanes nobody holds. `holdPlannedLaneV1` now holds the planned lane first. Between two driver runs (before that call) another command can still evict it.
- Reclaim removes one file at a time, dependants first, only while the next writer lacks room. A `fresh` generation gives up everything.
- Finished units are recorded in `<lane>/semio-retained-units.json` and credited to the next component of the same source snapshot and toolchain.
- A stage writer must find the bytes learned for its input (`stageHeadroomBytesV1`: greatest measured growth per wasm byte, plus 50 %, at least 512 MiB, at most the allocation; ledger `stage-growth.jsonl`), and the reclaim asks for the same. Without a measurement it is the whole allocation. Cargo passes are unchanged, as are the 2 GiB reserve and its watch.

## Forecast with 8.7 GiB free

Lane 4.4 GiB leaves 4.3 GiB free.

- **First component ever:** no stage is measured yet, so 4 + 2 GiB must be free and about 1.7 GiB of the lane are given up (2.7 GiB survive).
- **After one measured component:** the lane survives whole while a stage needs at most 2.3 GiB, which is up to about 7 times a 219 MiB wasm after the margin. The real ratio is not known; the stage caches of two components (743 MiB together) suggest well below that.
- The second component recompiles what the first one gave up.

| Component | Workspace crates | New with a whole lane |
|---|---|---|
| procedural | 1050 | 1050 (measured 1118 to 1294 compiler units) |
| flow | 856 | 162 |
| playbook-module-procedural | 936 | 29 |
| flow extensions bim, brep, dictionary, draw, list, logic, math, primitive, text | 524 to 935 | 1 each |
| playbook | 838 | 10 |

Compiler units are about 1.4 per crate (bim graph: 889 units for 630 crates), so roughly 230 for `flow`, 40 for the playbook module, a few for each extension, plus the resource-observing units the component needs that are not already in the lane.

Admission after a component: the warm history of `component` had one sample of 4.4 GiB. With a second large one the reservation exceeds the free space, and the admission then waits for other leases to end before it admits alone.

## Later findings (18:30, none of the runs below has finished)

### Suite timeouts

`♻️reclaim` failed identically at 12:55, before these changes (run `20261222T115527670Z…`). `closure` and `retry` failed there on the missing `profile`, so they have no timing baseline. By reading, one isolated case is: a new `bun test` process loading the driver graph, `cargo generate-lockfile` (closure and retry), creating and mounting a disk image, a planning and provenance pass over real files, and a 400 ms stub delay. Which of these takes the time is not known. `reclaim` allows its case body 60 s, `closure` 120 s for similar work. One closure case is queued.

### Discovery verification of the new rows

- A directory listed by a proc-macro is no compiler input (`read_dir` tracks nothing, and rustc cannot checksum a directory), yet the verification required it, so every directory row would have been refused. The capture and the current listing are now its witness.
- Test: `🔍️discovery/🕸️runtime/🧪️tests/observation-rows.test.ts` (8 accept and refuse cases, Python judge). Queued.
- Virtual source paths: settled by a real compile (see below); none arise for workspace sources.

### Compiler broker budget of 99 MB

An offloaded `check` booked the orchestrator plus 112 MB per wrapper and nothing for units that compile here: 2803 − 1024 − 15 × 112 = 99. It now books one compiler unit of the subcommand (640 MB for `check`), so the same grant carries 10 jobs and leaves 659 MB. TypeScript, Rust, fixtures and oracle changed. TypeScript test queued; **the Rust was not compiled**.

### Tooling check holding 2048 MB (not fixed)

The promoter grows its reservation in `due()`, before the capture; a capture that meets a missing import sleeps up to 32 rounds with it (`📤️promotion/🟦️.ts`, the `settling` loop). Declaring that sleep as a wait is not enough: the reservation is `retainReservation`, and `hostHolderLendActionV1` lends a retained holder only when child processes wait. Proposed: release the reservation before settling and reserve again for the next capture, in `🔁️promoter/🎟️capacity`; changing the lending rule would also let the non-lending rebuild scopes lend.

## Replaced by another machine, and patches (18:49 onwards)

- `g1-m10` replaced `native-build/component-pass` at 18:49. Its version added a call to `announcedSnapshotRebaseV1`, which the live `snapshot-rebase` module does not export, and lacked our reclaim and stage-headroom work. Our version was restored; it calls `rebaseBuildDirectoryToSnapshotV1` at the same place. Their `snapshot-rebase` arrived at 18:55; their call is now merged into our version and the patches regenerated.
- The other 47 changed files still carried our change at that time.
- `recompile-patches/*.patch` holds HEAD (a654c062bcc5) to working tree for those files; `recompile-patches.py` regenerates them and checks the round trip. A patch also contains whatever others changed in the same files since that commit.

## Virtual source paths and first test run (19:20)

- Real rustc through the wrapper (hash, recorder, fixture proc-macro, caller): `observation.json` holds real paths for a relative and for an absolute source. `canonicalSourceSpellingArgumentsV1` spells a source inside the workspace relative before rustc sees it, so no `/semio/workspace/` path arises for workspace sources. The un-remap in discovery verification was taken out again.
- Run `20261222T192002266Z-73437-rjtke9`: offload grant, offload admission, promoter, phased and degrade tests passed. Observation rows (wrong import) and settle release (wrong fake grant) failed on errors in the new tests; fixed. `current-admission.test.ts` fails because `publicationPhasedV1` is not exported by `build/sealed` (not part of this change).

## `publicationPhasedV1`

`current-admission.test.ts` (committed in f7277870) imports `publicationPhasedV1`, which no commit and no `.cache/f/lost` copy defines. Left as it is: its author most likely has the implementation on another machine, and admitting every command that needs current source at the publication size up front would work against the reservation release. When the implementation arrives, check it against `due.idle` in `build/sealed/promoter/capacity`. Reported as a blocker.

## Verification status (19:36)

- `20261222T193211796Z-96003-x0f86n`: settle release 4/4, real-rustc observation 4/4, promoter 7/7, phased 5/5, degrade 16/16, foreground capacity 12/12.
- `20261222T193616415Z-7057-0ej5ys`: observation rows 8/8.
- `20261222T193215045Z-96113-1jsuav`: the single closure case (`closure-scoped partial Cargo provenance: full success`) exceeded the suite deadline of 420 s (budget 300 s) without printing a result. Unverified; where it spends the time is not known.

## The real build (13 components, shared lane)

The 13: `flow`, its extensions `bim brep dictionary draw list logic math primitive text`, `playbook`, `playbook-module-procedural`, `procedural`. Generation2D and Generation3D have the same closure. Sharing one lane needs no switch (`share: "owner"` is the default of the component driver).

Command, from the repository root (waits for replication, builds, then serves; long-running, start it in the background):

```bash
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END"
SEMIO_REPO_SELF_REINSTALL=off bash "$T/serve-when-complete.sh" generation3d "$PWD/$T/🗑️generated/g3d-build.log"
```

It runs `repo ./📜️script.ts dev playground generation3d react prototype` with `SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype`.

Do **not** run `storage-guard.sh` beside it: it deletes a lane once a pass has finished, which is the lane the next component reuses.

### Before starting

- Native check of the procedural component passed.
- No compile job running (`python3 "$T/one-local-cargo.py" list` shows none `running`); stop the runner or hand in nothing until the build ends. No `one-local-run.py` test running.
- Lane volume (`df -h /Users/ueli/.l/3f08/x/p-16c1dec9/m`): at least 6 GiB free for the first component (lane 4 GiB and the 2 GiB reserve). At 20:50: 7.8 GiB of 12. Host disk: 14 GiB free.
- Memory: the 3276 MB floor plus the build's reservations must fit; `sysctl vm.swapusage` well below 2.5 GB.
- `replaced.log` shows none of the changed files (`python3 -I "$T/recompile-patches.py"` regenerates the patches; `recompile-patches/` applies with `patch -p1`).
- Nobody runs `repo-mcp:install`.

### What shows that crates are reused

- Build log, per pass: `[native-build] <pass> prototype <workspace>: exit 0, n/n component(s) linked, U unit(s) in S s`. After `procedural`, later components should take a small part of its time.
- Build log, at the end: `[native-build] U unit(s) processed, R reused`.
- `/Users/ueli/.l/3f08/x/p-16c1dec9/m/u/x/p<hex>.jsonl`: one row per unit with `kind` `hit` or `miss`. With the shared lane one such file grows for all components; a new file per component means the lane is not shared. Cargo-fresh units write no row, so few rows after the first component is the expected picture.
- `[native-build] <pass>: <n> MiB of the prediction are outputs of earlier attempts that are still present in the lane`: credit for finished units. `no storage credit for …: context differs in: …` names why not.
- `reclaimed <n> file(s), <m> MiB no remaining pass needs`: what the next component has to recompile.

### If a stage is refused

- `No space left on device for the admitted native build reserve (… free, … required)`: note the two figures. Free space that is not the shared lane (finished lanes of other owners under `m/u/l` that no process holds), then start the same command again; finished units stay and are credited. Never delete the lane whose `.jsonl` this build writes.
- `[capacity] growth request component-build: <n> MB` repeating every few seconds: the pass waits for the machine ledger to grow the build's grant by that much and compiles nothing meanwhile. It does not end by itself while the memory is missing; free memory (end other jobs) or stop the build.
- Exit 75 or `NOT RUN (capacity …)`: memory or an earlier request; start the same command again when the named holder has ended. Do not lower the floor or set a fresh generation.
- `recompiling in the held lane because compiler evidence disagrees on <path>`: not a refusal; a source changed under the build.
- Missing module (`unresolved-module`, `Cannot find module`): `serve-when-complete.sh` waits and retries by itself.

## Why the single closure case was silent

A traced run shows the pass repeating `[capacity] growth request component-build: 9858 MB` every 5 s, with `0/3 component(s) staged`. The case runs inside the grant of its `repo test-file` job (768 MB) and inherited it: a stub pass has no unit history, so it predicts three cold components, and the driver asked the real machine ledger for that. No compile job, lane, disk image or lockfile is involved. Fix: the stub harness (`component-pass/tests/stub`) no longer passes the ambient grant to the driver; laws that need a parent grant already pass their own with a private ledger.

## What the real build asks the ledger for, and the cap

The playground builds one component per driver run, so a pass forecasts that component's final plus 512 MB footprint and the driver's own memory. From the lane's unit history: `procedural` 3708 MB, `flow` 2812 MB, each of the 11 never recorded 4412 MB (1.15 x p90 of the four recorded finals). Needed grant about 3.6 to 5.2 GB; this machine can grant 13108 MB at most, but had only 2 to 3 GB spare today.

Changed: the pass forecast (`fittingPassPeakV1` in `component-pass/job-slots`) counts fewer compiles at once, down to one, until this machine can hold it, and says so once (en, de); if one compile does not fit, the existing bilingual refusal fires. A pass whose grant carries the driver waits 30 s (not 900 s) for more and then starts with what it holds. Test `job-slots/tests/capped-growth`. Not changed: a single compiler unit that needs more than the grant still asks through the unit broker and may wait there; a grant that does not carry the driver still waits for a wider one.

## Verification after the cap (21:01 UTC)

- `20261222T210111690Z-4777-14buok`: all 10 `component-pass/job-slots` suites pass (capped growth, zero grant, growth, parent grant and the others). A pass whose grant carries nothing is now refused (bilingual) instead of running on nothing.
- `20261222T205325769Z-83446-g40yxr`: closure (full) and reclaim pass; `retry` fails three cases with no staged component, cause not determined.
- `g1-m16` replaced `unit-cache/script.ts` and `core.ts` at 21:54; both changes are merged.
- `20261222T210159461Z-6378-69u0gs`: one type check over all 25 changed TypeScript files, 0 errors (the older errors in `component-pass`, the law storage, `driver-stages` and `unit-cache` included).

## Retry suite

The three failing cases build, stage and report success; they looked for `component.wasm` after the run had ended. `endRunV1` removes every work file of a warm run at its end (the listing held only `owner.json` and the report `r`), so a staged component exists only while the run's stages consume it. The test now reads it inside its stage (`linked.staged`). Not a fault of the pass: a repeated build neither loses a component nor starts from zero because of it. `streaming`, `snapshot` and `real` also read the stage path after a run and were not run.
- The two warm-graph cases read the unit-graph receipt from the run log folder after the run, which `endRunV1` removes too; that read moved into the stage. `20261222T220944310Z-40431-2l27p6`: retry suite 10/10.

## Expected times of the 13-component build

Basis: this morning's `procedural` run, 4411 s whole (cargo pass 4150 s for 1299 units, about 3.2 s per unit; stages and provenance about 260 s; 1118 units, run `wlKL4YB`). Only the first figure is measured; the others are estimates from the new crates of each component with a shared lane (about 1.4 units per crate) plus a fixed part per component (Cargo's freshness pass, the final wasm link, describe, materialize, provenance), guessed at 5 to 8 minutes.

| Component | New crates | Expected | Look closer after |
|---|---|---|---|
| the first one built (`procedural` in this table) | 1050 | 75 to 100 min | 2 h |
| `flow` | 162 | 15 to 25 min | 45 min |
| `playbook-module-procedural` | 29 | 7 to 12 min | 25 min |
| `playbook` | 10 | 5 to 10 min | 20 min |
| each of the 9 flow extensions | 1 | 5 to 10 min | 20 min |

Whole build: about 3 h, plausible range 2.5 to 4.5 h.

- The first component compiles everything whatever its name: the unit cache version 4 retired the stored entries. If another one is built first, it takes the first row and `procedural` gets cheaper.
- Slower than the table is likely if no fleet machine takes Cargo units, as was the case today.
- A lane that had to be reclaimed (`reclaimed … file(s)`) makes the next component rebuild what was removed.
- **Stall:** the progress line (`[native-build] N unit(s) processed, …`, every 30 s) keeps the same `N` for 15 minutes with nothing running, or `growth request component-build` repeats. A final link alone can keep `N` still for several minutes with one unit running; that is not a stall.

## streaming, snapshot, real (run 20261222T230028135Z-56832-0ovec3)

- `streaming`: the staged-file check now passes; the first test then fails because the prototype lane did not overlap the first release lane (line 21), the other six fail within milliseconds after it. Probably machine load (local memory admission), not verified.
- `snapshot`: its nested `repo cargo` was refused, "the parent capacity grant ended while this command started".
- `real`: `Invalid Binaryen directory: <sealed snapshot>/.cache/b/t/m`.

## Binaryen in the real build (by reading, 2026-12-23)

- The prototype profile is not shipped (`ComponentProfilePolicies.prototype.shipped = false`), so `optimizeComponentCoresV1` returns before `wasm-opt`: the real build (`SEMIO_BUILD_MODE=prototype`) does not use Binaryen. This morning's working build was also prototype.
- Where a release build does use it, it resolves from the live repository root (`work.repoRoot`; only `sourceRoot` is the snapshot): `.cache/b/t/m/binaryen/130/darwin-arm64-79d3ab9f…`. Checked: every directory of that path is a real directory, both files match the receipt checksums, `wasm-opt --version` answers 130.
- The `real` suite failed because it runs the driver inside a sealed snapshot, where `.cache/b/t/m` is a symbolic link to the live tool store, and `regularDirectory` refuses links. A test-environment fault; not fixed.

## One snapshot before the descriptor emitter (2026-12-23)

The emitter was compiled from the live tree by the readmission `components describe`, long before the run source was captured. Now that describe builds `--snapshot-sources`, the playground run gives itself a snapshot step (kept when the caller declared one, as `start-build.sh` does); the existing lock scope already settles the emitter's manifest in the snapshot. So emitter, lock check, staleness check and component builds read one copy. Not yet run.

Still read from the live tree during a run: the Cargo preparation of the selected workspaces before the capture (lock refresh, no compile), the playground stages `generated`, `catalog`, `session` and browser support, the component plan and crate metadata, all TypeScript of the build, the descriptor pairs (written and read on the live root), and at serve time the shell modules.

Reuse from the unit cache under the snapshot root: expected for units stored by an earlier run of the same sources (paths are spelled workspace-relative). Misses: units that observe compiler resources (never stored), build scripts, and anything whose source or dependencies changed. Not verified by a compile.
