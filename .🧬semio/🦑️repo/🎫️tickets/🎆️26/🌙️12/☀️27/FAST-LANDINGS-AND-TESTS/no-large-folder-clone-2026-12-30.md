# 🐜️ No large folder is cloned at once (30 December)

**Nothing was run: no test, type check, build or copy.** All times for the new way are estimates.

`L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, `B` = `L/🏗️build`. Line numbers are live's.

## Two stages

| Stage (`~/.local/share/semio/`) | Files | Sum | Fit, reach | Lands |
|---|---|---|---|---|
| `no-large-folder-is-cloned-at-once-stage` | 15 | `7d7aeb27f2bf05cb0d545e879058944215fcacb37ee8800953bcba906e06e163` | fits; clean (2 files in the sync digest) | first |
| `snapshot-lanes-are-copied-in-portions-stage` (after the first) | 2 | `beaf6318aae31fe77fbe5976beb2f85952ad923a56ae6dc3a5c261209ae08ca3` | fits; clean (1 file in the sync digest) | after `lockWaitSeconds` is settled; it is the fall back of the takeover design below |

Stage 1 changes pool copies only (`🎭️stage-run`, `🪟️overlay/🔄️refresh`, `🔁️change-sync`, `cloneTreeV1`); a worker's snapshot does what it does today.

## The helper (`🧰️framework/🔨️modules/📁️filesystem/🐜️tree-copy`)

- **A folder with at most 200 entries below it, subfolders included, is one `clonefile` call** (`folderCloneEntries`; macOS; no link followed). Everything else: one clone or plain copy per file, folders made and walked. A refused call falls back to the walk.
- Portions of 200 entries, then a rest as long as the portion (0.05 to 1 s): the numbers of `gentle-copy.py`, in `🧬️schema/🔣️.json`, which no native program reads.
- Links stay links, modes and times kept, vanished entries left out; laid in `~part-<pid>-<hex>` beside the target and renamed when complete; progress, cancel, sweep of ended processes' leftovers.
- Port `proceed` for "may I go on": nothing wires the hub's beat and quiet mark yet. No machine-wide lock (`gentle-copy.py` has one).
- Trace: a copy of 200 entries or more writes `started`, then `done`, `cancelled` or `failed` (start, end, source, entries, longest single step) to `.cache/f/tree-copy/exit.log` of the checkout, through the bounded row log of the resident service (200 rows, 64 KiB; two processes appending at the bound can lose a row). A `started` alone was cut off.

### Why subtrees and not only folders without subfolders

The harm grows with the entries of ONE call, so the bound is on entries, wherever they lie. Counted on the git index (453,412 tracked files, 196,550 folders, 2.3 files per folder):

| Rule, at most 200 | Calls | Entries inside calls |
|---|---|---|
| folders without subfolders | 126,182 | 55 % (little saved: a call holds 1.8 files) |
| whole subtrees | 33,831 | **77 %** |

Harm of one call (from 4,000 entries = 224 ms): about 11 ms for 200, the size of the file-by-file figure (9 to 21 ms). Not measured for this shape.

## Price (estimate)

Scaled to a whole snapshot of 224,754 files (about 322,000 entries with folders). One entry by itself 0.5 to 1.6 ms (upper figure: `cp -cR`, 197,867 entries in 316 s at load 50, measured; lower: guess); inside a call 68 µs (13.5 s for 197,867, measured); a call with its counting 1 to 3 ms (guess).

| Way | Whole copy |
|---|---|
| one call (today) | 13.5 s (measured); first pool build about 34 s of clones |
| file by file with rests | 5 to 17 min (the earlier "4 to 12" had left the folders out) |
| **subtrees of at most 200 (the stage)** | **2.5 to 6 min**, about half of it rests |

The first pool copy (about 230,000 files) is of the same size.

## Whole lane copies on a worker (by reading)

`B/📸️snapshot/⏩️advance/🟦️.ts`, `refreshLaneV1` (about :433-481):

| Reason | When | Whole copy? |
|---|---|---|
| `pin-invalid` | new lane, pruned lane, or **a copy that was interrupted** (a whole copy removes the pin first) | yes |
| `directory-missing` | lane folder gone | yes |
| `overlapping-paths` | a changed path lies above another | yes |
| `history-expired`, `history-unusable` | older than the change log (500 generations), or a full verification row | **only if the lane has no closed manifest**; otherwise reconciled by the difference |
| `donor` (`🟦️.ts:569-583`) | seeding from a sealed lane | yes, of the donor |

So the usual cause is a lane that does not exist: more commands at once than lanes, or lanes pruned (`📸️snapshot/🔣️.json` `storage`: 3 recent lanes stay, others go after 60 idle minutes, at most 6, age 8 h; disk pressure prunes too). A slower copy is interrupted more often, and an interrupted one starts over.

### Count for 30 December (read 21:01 to 21:10)

**Recorded whole lane copies: hub 0, each of the 22 workers and `g1-server` 0. That is a lower bound, not a finding that there were none.**

| Looked at | Result |
|---|---|
| Hub: all 16,272 run outputs of the day (`.cache/f/runs`) and all task logs, for the clone sentence in English and German | no line |
| Hub lane folder `~/.l/3f08/s`: one lane, `repo-3`, created 16 December | not made anew today (**inferred**: that a clone keeps or renews the creation time was not checked). A lane made and pruned the same day leaves no folder, reader entry or record |
| Hub verdict ledger `voids.jsonl` | 4 snapshot runs reached a verdict today (09:01 to 18:06); it says nothing about how the lane was laid |
| `origins/<machine>/`: top-level `.json` and `.txt` of every machine | no line; today's cleanup results hold no snapshot-lane class |
| Worker lines forwarded into hub runs | captures only: `g1-m17` 01:49 (68,605 files, carried source), `g1-m16` 13:26 and 13:48. None says whether a lane was copied |

**Not covered:** every worker's own run outputs and task logs (they stay there); commands whose output no run record keeps; lanes pruned by disk pressure; rings of `metrics/` (binary host figures) and store blobs, not read.

## Design: take over an idle lane instead of copying (not built)

**Who holds a lane.** The lease folder `<base>/<lane>.lock` (`owner`, `started-at`, `generation`), taken by `snapshotLeaseTakeV1` (`🔒️lease/🟦️.ts:69`; one custody `lane:<lock>`, published by a rename at `:88`). Besides it: readers `.lane-readers/<lane>/` (`👁️lane-readers/🟦️.ts:19`), and a process standing in the folder (`🧹️lanes/🏃️held.ts`). The choice today: `snapshotTakeLaneV1` (`🪨️lane-store/🟦️.ts:40`) tries only `<name>`, `<name>-2` to `-6`, then `<name>-<pid>`: **a new agent name gets a new lane and a whole copy while another name's lane lies idle.**

**When.** No free lane of the name's own pool has a pin.

**Idle, proven, in this order (donor = the idle lane):**
1. Its lease is taken without waiting and not re-entrantly. A holder that died, or whose pid now belongs to another process (start time differs, `:12`, `:93-97`), is cleared by the take itself.
2. `snapshotLaneRetireBeginV1` (`:47`) succeeds: no live reader, and the marker refuses new ones. A marker of a dead process blocks nobody.
3. No process has its working folder inside, no volume is mounted there.
4. It has a pin and a closed manifest, and no `<lane>.frozen` (own writes not yet brought home).

**Steps** (the taker already holds the lease of the new name):
1. Delete the donor's `<lane>.lane.json`. From here on the folder is never used as warm.
2. Rename the folder to the new name (an unpinned leftover there is retired first), then `manifest.json`.
3. Delete the donor's `receipt.json`, `execution.json`, `imports.json`, `linked.json`, `.used/<donor>` and its reader folder.
4. Point the lane's own absolute links anew from the manifest rows, as a whole copy does today (`⏩️advance/🟦️.ts:494-496`).
5. Write `<new>.lane.json` with the donor's generation and `cutGeneration` 0.
6. The ordinary refresh follows: it replays the change log; dependencies are bound again because the stamp is gone.

**Two at once.** The deciding step is the donor's lease. The loser gets nothing from the take, tries the next idle lane, else copies (in portions). The pruner takes the same lease.

**Crash.** Before step 5 the folder lies unpinned under the old or the new name: the next run finds `pin-invalid` and lays it whole, or the pruner removes it. The dead process's lease and marker are cleared as above. No state is reused half changed.

**What remains of the old lane:** nothing under its name; `.reuse` records naming it answer `moved`.

**Old name or old snapshot in the lane:** own-tree links are absolute (`📸️snapshot/🟦️.ts:312`), step 4. Dependency links are relative on macOS and Linux (`🪟️overlay/🟦️.ts` `landBindDependenciesV1`), junctions on Windows are absolute and rebound by step 6. Root inputs are thawed as today. Build state keyed by the source path is lost, as with a fresh copy (**inferred**).

**Linux, Windows.** Linux as macOS (`/proc` for working folders). Windows lists no working folders: lease, readers and the rename itself guard; a rename refused for an open handle restores the pin and tries the next lane or copies.

**Tests (to write).** Decision table as JSON vectors with a Python oracle; a new name takes the idle lane while the clone port throws; a lane with a live lease, a live reader, a standing process, `.frozen` or no pin stays; a dead and a reused pid are taken over; **two processes and one idle lane: one renames, one copies, both end right**; a stop after each step, then a correct next run; afterwards no link below the lane resolves into the old name, also after a new lane of the old name exists; a refused rename (port) ends in a copy.

**Open points.**
- **Simpler way to the same aim: lease the idle lane under its OWN name.** No rename, no link rewrite, no record to delete, path-keyed build state stays. Only the name no longer says who uses it. It changes the pool in `snapshotTakeLaneV1` and little else. To be decided before the rename is built.
- How long a lane must have rested before another name takes it (else two agents take each other's lanes in turn).
- Lanes named by a `.reuse` record: skip them, or let an explicit pin fail.
- It helps only while a lane is idle. When all are busy, a new one is still copied.

### What is left to measure

**Nothing for the design, so no run on `g1-m21` is prepared.** A takeover copies nothing; the time of rename and links belongs to new code and is shown by its tests. A fallback copy records its own duration in the trace once stage 2 is live. What stays open is a decision: `lockWaitSeconds` for stage 2, set from the estimate (above 6 min, below `readerMaximumSeconds` 1,800 s) or from the first trace rows. Running a measurement through `offer-staged-test.ts` or `repo fleet run` was not examined after this change of order.

## Callers that clone a folder with one call today

| Place | Size | Machines | Stage |
|---|---|---|---|
| `B/📸️snapshot/🪟️copy/🟦️.ts:12,29` (from `📸️snapshot/🟦️.ts:583,723`, `⏩️advance/🟦️.ts:398,487`) | **large** | every worker, hub, developer | 2 |
| `B/🚉️land/🎭️stage-run/🟦️.ts:208-211` through `🐑️clone/🟦️.ts:17` | **large** (first build of a pool slot) | hub mostly | 1 |
| `B/🚉️land/🪟️overlay/🔄️refresh/🟦️.ts:175` | **large** | hub | 1 |
| `…/🎭️stage-run/🟦️.ts:219`, `🔁️change-sync/🟦️.ts:101` | small to **large** | hub | 1 |

### Bun's `cp` and `cpSync` (read in Bun 1.4.2's source, not tried)

Recursive, with none of `filter`, `dereference`, `preserveTimestamps`, `verbatimSymlinks`, `mode`, `errorOnExist`, on macOS, tree of files and folders only, target absent: **one `clonefile` for the whole tree** (`src/js/internal/fs/cp.ts`, `tryNativeFastPath`). Not in the stages.

| Caller | Tree | Can it be large? |
|---|---|---|
| `🌎️hub/🤝️integration-harness/🟦️.ts:188` | a published trusted-catalog generation (compiled plugins) | possibly (size not measured), but runs in tests only (main session) |
| `B/🌐️remote-cache/🧶️nx/🧰️scratch/🟦️.ts:25` | the Nx package: 1,498 to 1,635 entries on the hub | middle (about 90 ms) |
| `L/⚡️caching/🦀️cargo/🕸️wasm-bindgen/🩹️reduced-memory/🟦️.ts:51,52` | two crate sources | no |

Searched for calls written on one line, tests and tickets left out: the repo and OS-dev modules of the framework, `🌎️hub`, `🎓️teaching`, `.storybook`; in `✏️s` and other products only `📜️script.ts` and Vite files.

## Per file already (unchanged)

`landCloneTreeV1` (`cp -cR`, `B/🚉️land/🪟️overlay/🟦️.ts:71,76`) and dependency adoption (`/bin/cp -c -pR`): large, no rest; per file is inferred from the timing above. Relink, fleet setup, carry, playground overlay cut, activation instances, sandbox fallback, Vite copies: their options keep Bun entry by entry. CAS, task view, journal: single files. `📏️short`: one probe file. The resident watcher copies nothing.

## Rust (not changed): no large folder clone found

`📸️snapshot/🪟️copy/🦀️.rs` clones files and links only (4 workers, no rest). `📒️journal/🐘️clone/🦀️.rs:19` clones one blob but with flag 0, which follows a link: next native release, pass `CLONE_NOFOLLOW`. `📝️workspace/🪞️copy/🦀️.rs:42` clones one open file.

## Hub tooling

`parallel-stage-test.sh` clones nothing whole since 20:37 (main session). Other scripts of this folder call `clonefile` on folders (`split-tests-view.py:10`, `directory-clone.py`, `mirror-clone.py`, `overlay-by-clone-disk.py`).

## Limits (for stage 2, and for a cold pool build)

| Limit | Value | Where | Risk |
|---|---|---|---|
| **An advance waits for lane copies from the base** | **120 s**, then `snapshot-base-lock-busy` | `📸️snapshot/🔣️.json` `lockWaitSeconds`, `⏩️advance/🟦️.ts:111` | **certain** for stage 2 when a change arrives during a whole copy |
| Reader registration void | 1,800 s | `readerMaximumSeconds` | none |
| Tool call of an agent | 120 s, at most 600 s | harness | likely |
| Gate test budget | 600 s | `B/🚉️land/🔣️.json` `testBudgetMs` | possible, if a cold build counts into it (not checked) |
| Landing lock stale, hold | 20 min, 60 min | same | low |
| Remote type check, test | 1,800 s, 900 s | same | low |

## Owed runs (none run)

From this ticket folder:

```sh
export SEMIO_REPO_CHANGES=off SEMIO_LAND_REMOTE=never SEMIO_REPO_SELF_REINSTALL=off
A=no-large-folder-is-cloned-at-once-stage; Z=snapshot-lanes-are-copied-in-portions-stage
python3 -I imports-resolve.py $A $Z
node --max-old-space-size=8192 type-check-stage.ts --json /tmp/$A-types.json $A $Z
python3 -I tests-only.py $A
```

Then from the checkout root (green with `$A`, red with `$A-red-CHECK-ONLY-stage`):

```sh
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
R=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/parallel-stage-test.sh"
sh "$R" $A "🧰️framework/🔨️modules/📁️filesystem/🐜️tree-copy/🧪️tests/🟦️.ts" "$L/🧺️tree-copy-log/🧪️tests/🟦️.ts" \
 "$L/🚉️land/🎭️stage-run/🐑️clone/🧪️tests/🧱️volume/🟦️.ts" "$L/🚉️land/🎭️stage-run/🐑️clone/🧪️tests/🟦️.ts" "$L/🚉️land/🎭️stage-run/🧪️tests/🟦️.ts"
sh "$R" snapshot-lanes-are-copied-in-portions-stage "$L/📸️snapshot/🪟️copy/🧪️tests/🟦️.ts"
```

The second test call assumes the script lays the `after` stage too (not checked); else after stage 1 has landed. Red on live is certain for "a link stays a link" and "a cancelled copy"; the 1 s gap case is not (one call takes about 1.1 s for 20,000 files). The volume file writes 20,000 files: run it on a quiet machine. Also owed: pool, interrupted-run, overlay and advance tests; Linux and Windows.

## Overlap

`stage-overlay-is-cloned-anew-stage` (does not land) shares `🐑️clone/🟦️.ts`, its tests and `🎭️stage-run/🟦️.ts`, and clones large folders. `copies-have-their-own-nx-folder-stage` shares no file. Other waiting stages were not checked.

## Unsure

- Types.
- Whether new test files must be entered in `🗂️suites`; whether a snapshot sweep takes a `~part-` folder beside a lane for a lane.
- A cancelled copy in a long-lived process leaves its `~part-` folder until that process ends.
- A folder that grows between counting and cloning goes in one call with more than 200 entries.
- Entry-wise folders lose extended attributes; cloned ones keep them.

## One real pool copy before stage 1 lands (program ready, not run on live)

Start: `sh real-pool-copy.sh` (this folder); clear: `sh real-pool-copy.sh --remove <the folder it names>`; report: `real-pool-copy.report.json`. It builds `bounded-mirrors/turn-6`, lays the copy into a new `~/.l/rc-<4 hex>` under a macOS sandbox that refuses every write outside it (so live, the store, the pools and the lanes cannot be written; it calls `withStageOverlayV1` with its own base, a pool of one, no journal, an empty body, so no lane is laid). The baseline gap is measured for 10 s first. It does not remove by itself.

Tried on a made-up checkout of about 3,500 files (30 December, 23:16 to 23:28): complete run with 0 faults; SIGINT stops it ("NOT complete", exit 3); the old-beat limit stops it (forced); the remover refuses a pool and a folder without its marker, and left a link into live untouched. **Not tried:** the real checkout (size, time, real dependency trees), the 32 GiB and 25 minute limits (same path as the beat limit), a killed run's leftovers.

Judged apart, not as faults: files at the root of the checkout get a new time (the linker copies them, not the helper; same today, seen on the made-up checkout); folders that the walker makes (not the helper) do not keep their time. Dependency links inside `node_modules` are not sampled.

Tests the stage touches: `real-pool-copy-tests.txt` (24 files by `touched-tests.py`; a second column marks new ones, the one that lays 20,000 files, and the one that names sandbox folders). No file calls `sandbox-exec` by its own text; whether one needs a sandbox through what it imports shows only when run.

## Which commands take a snapshot lane (31 December, read, nothing run)

`L/🏗️build`. The front door calls the snapshot hook (`🚪️door/🟦️.ts:168-170`) for the words of `📸️snapshot/🔣️.json` `commands`: `cargo`, `test-file`, `typecheck`, `test` (root mode), `run`, `run-many` (digest). Never a lane: inside a lane or a script invocation, `SEMIO_SOURCE_SNAPSHOT_MODE=off`, `--help`/`--dry-run` (`📸️snapshot/🟦️.ts:126-135`), or a root that is a `~/.l/<hash>/…` overlay (`:706`). A lane is laid whole when no free lane of the name's pool (`SEMIO_AGENT`, else `repo`, `-2` to `-6`) has a valid pin (`🪨️lane-store/🟦️.ts:40`).

| Command | Lane | Condition | Place |
|---|---|---|---|
| `typecheck` (live) | yes | always; its stale producers start `repo run-many`/`run` on live with the snapshot variables removed, which refresh a lane too | `🔬️typecheck/⌨️command/🟦️.ts:49-71,137`, `🔬️typecheck/🟦️.ts:362-372` |
| `cargo` (also `cargo build`; no `cargo-build` word exists) | yes | live root | policy |
| `test-file`, `test` | yes | live root | policy |
| `run`, `run-many` | yes | only once this machine has a persistent base (`⏩️advance/🟦️.ts:579`); without a fleet store a new lane is seeded by a whole clone of a donor (`📸️snapshot/🟦️.ts:499`); bootstrap targets of repo itself excepted (`🚪️door/🟦️.ts:111`) | |
| `run`, second time | **yes, always whole** | the running task asks for a fresh snapshot: lane `retry-<random>` | `📸️snapshot/🟦️.ts:821-828` |
| `stage cargo`, `stage lock` | **yes** (read, not observed) | the live Cargo door (default once a sealed implementation exists): `repo cargo` with root = live, no snapshot switch set | `🎭️stage-run/🦀️cargo/🟦️.ts:50-54`, `🚦️gate/🚪️door/🟦️.ts:12-17` |
| `stage test` | no | runs in the overlay; a test that itself starts `repo` on live does | `📸️snapshot/🟦️.ts:706` |
| `stage typecheck` | **no** | the gate check passes no producer, so stale outputs start nothing | `🚉️land/🔬️gates/🟦️.ts:180-186` |
| `land` | yes for Rust checked here | `repo cargo` through the live door; also the workspace check; type check and tests take none | `🚦️gate/🟦️.ts:127-129`, `🔬️gates/🦀️workspace/🟦️.ts:64` |
| `fleet schedule` (health role), `broken sweep` | yes | own lanes `compile-health`, `broken-sweep` | `🏥️compile-health/⌨️command/🟦️.ts:26`, `💥️broken/⌨️command/🟦️.ts:25` |
| `affected`, `graph`, `capacity run`, `tools setup`, promote/seal | no of their own | a `repo` command they start can (`capacity run -- repo cargo …`); tasks of `affected` not followed | policy |

## Part 2: lease an idle lane under its own name (not written)

`snapshotTakeLaneV1` also tries, after its own pool has no pinned free lane, the other pinned lanes of the base (newest first): lease without waiting; no live reader, nobody standing in it, no `.frozen`, a closed manifest; not `source-*`, `compile-health`, `broken-sweep`; rested for a declared time. About 8 files, 250 lines, of which 50 are production code: `🪨️lane-store/🟦️.ts`, the snapshot policy and its schema, the notice and its texts (en, de), a new test with vectors and a Python model (race of two processes, live lease, reader, standing process, dead and reused pid, unpinned, resting time, then a second run of the owner).

## Portions first, then idle lanes (31 December, written)

| Stage, in this order | Files | Sum | Fit, reach |
|---|---|---|---|
| `snapshot-lanes-are-copied-in-portions-stage` (stands on live) | 12 | `a37075af5424fbb73799bc319413afcf4b72a321356d82597983adeaf270d24a` | fits; clean |
| `an-idle-lane-is-taken-over-stage` (after it) | 10 | `2836a74581bbac94ce22e2735fcfcafbea11bba6f79c877cc87cbfcdab27658e` | fits; STOP native 1: the snapshot policy `📸️snapshot/🔣️.json` is read by `🧩️units/🐹️go/🪆️suite-port/🦀️.rs:23` |

- **Waiting counts progress.** A copier touches `<base>/main.beat` and its own reader entry at most once a second (`💓️beat`); a waiter of the base or of its readers gives up only after `lockWaitSeconds` (still 120) without a change of that file, with a message in English and German. A dead reader is not waited for.
- **Gives no mark:** the `cp` way (Linux, or a refused copy), the removal of an old lane before a whole copy (about 100 s measured under load), the wait for free inodes.
- **Idle lane:** leased under its own name; conditions in `snapshotIdleLanesV1`; rest 120 s. "A caller waits for it" is read as a `.reuse` record with the digest of the lane's receipt; such a record does not expire. A release marks `<lane>.lane.json` as used.
- **The second fresh snapshot of a `run`** takes an idle lane too through the same choice; the lane it still holds is excluded by its lease.
- **Tried** (bun 1.3.14, sandboxed scratch copies of about 5,250 source files): both stages together 142 of 142; stage one alone 137, 2 fail for a missing Python toolchain. Behaviour tests on live's text: 10 of 13 fail (waits and takeovers), 3 pass (refusals). No type check.

### After the main session's decisions (31 December)

| Stage | Files | Sum |
|---|---|---|
| `snapshot-lanes-are-copied-in-portions-stage` | 12 | `82917124b321c9721533cdcddb68c6760f942c203a02758174df850533c778c9` |
| `an-idle-lane-is-taken-over-stage` (after it) | 11 | `39e6e56e0e703e6cb14c02a70cd91a95fe2d6665158a39efecc6d1d515314991` |

Both fit live, `stage-reach` clean (no native input any more), no dropped names. The takeover values have their own file (`🤝️takeover`). A removal before a whole copy marks progress (`snapshotRemoveMarkedV1`, 64 entries at a time); the `cp` way and the wait for inodes mark while they run. A saved record keeps a lane while younger than 60 minutes or while a process waits for it. **LIMIT, Windows:** nobody can list standing processes, so a lane of another name is used only after more than an hour unused, with an ended lease; rows of the decision table test it on every system. **Not run since these changes:** only a transpile and import check.
