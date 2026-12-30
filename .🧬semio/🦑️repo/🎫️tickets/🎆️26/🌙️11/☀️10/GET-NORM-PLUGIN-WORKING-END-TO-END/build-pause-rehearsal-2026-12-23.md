# Build pause rehearsal (23 December, 05:05)

Script: `build-pause.ts`, test `build-pause.test.ts` (2 pass). Nothing was applied to the live tree; no Rust was compiled and no norm run was disturbed.

```
bun build-pause.ts                     rehearsal (default): copies about 4,000 touched files (32 MB), applies, undoes, compares with live
bun build-pause.ts --go                rehearses first, then applies to live; stops at the first refusal
bun build-pause.ts --go --run=<folder> resumes a stopped run
bun build-pause.ts --undo=<step|all> --run=<folder>
bun build-pause.ts --phase=after       what follows the pause while norms run again
```

`--from`, `--to`, `--skip`, `--slot=<file>=<path>`. A `--go` run records into `build-pause-record-<stamp>.md`; undo copies and command logs are in `~/build-pause/<stamp>`. Command steps have no undo. The rehearsal runs no command, so none of the commands is proven.

## Decisions of 05:20 and state of 05:35

Norm runs keep priority; A goes in at the first gap with no norm ready, at the latest directly before B. The arena change is in B. The proc-macro fix is in no pause (coordinator, 05:40): the backup of the 61 entries and the evict-last patch cover the risk until the goal is reached; `double-build` runs after the release acceptance and a fix from it costs one full rebuild then. Rehearsal of 05:35: no step refused or blocked, undo leaves 0 files different. Empty slots: the EN 1995 classes, the EN 1991/1997/4108 labels, EN 1994 tube, the VDI 3805 and ISO 16757 oracle texts. `arena-tests` leaves one FEM test file out in the rehearsal only: that file has CRLF line ends and the copy is not a git repository; `git apply --check` in live takes it.

## Group A (tooling) and group B (norms rebuild)

`bun build-pause.ts --group=a` and `--group=b`; without it both, A first. `--phase=after --group=a|b` likewise.

| Step | Group | Changes units the norm crates depend on |
|---|---|---|
| `image-growth`, `content-age`, `evict-host-last`, `first-wins`, `slow-fleet-cheap`, `cas-isolation` | A | no, only tooling |
| `stage2` (26 of its 30 files), `second-build` | A | no |
| `lane-wait`, `one-floor`, `queue-fields`, `ordering`, `red-fixes` | A | no |
| `stage2-dependency`, `native-repo` | A | no |
| `arena` (slot), `arena-tests` | B | **all 15** (`ui-contract` values) |
| `decoder-close` (the other 4 files of stage 2) | B | **all 15**: `semio-plugin-reactor-core`, `semio-plugin-testing-caller` |
| `rows-din16798`, `rows-en1998`, `rows-en1995`, `registry-tables` | B | **all 15**: `semio-s-plugin-norm-ndp` |
| `din18599-existing` | B | DIN V 18599 only |
| `din18599-shared` | B | none (test lists) |
| `en1999-weld` | B | **all 15**: the shared DSL schema document index `norm.json` is read while the mutation crates of every norm expand |
| `en1998-q`, `en1998-modal` | B | EN 1998 only |
| `design-cases` | B | **all 15**: compliance and design-case crates |
| `design-cases-norms`, `markers` | B | EN 1990, 1991, 1992, 1993, 1994, 1996, 1998 (markers: each norm that adds one) |
| `stated-zeros` | B | **all 15** |
| `number-classes` | B | **all 15** (the SQL is embedded) |
| slots of EN 1995 classes, EN 1991, 1997, 4108 labels, EN 1994 tube, VDI 3805 and ISO 16757 oracle texts | B | that norm only |
| `twins`, `twins-check`, `freeze` | B | no own change; `freeze` brings every live change into the frozen tree |
| `rust-tooling`, `double-build` (after) | A | no |
| `job-probes-on/off`, `job-batch` (after) | B | probes touch `semio-framework-job-native-turn` in live only, and are taken out again |
| `hub-descriptor` (after) | B | no |

Basis: the crate closure of the 15 norm workspaces (1,750 manifests), the files recorded in 2,515 dependency files of the build lanes, and the `include!` paths. Read, not proven by a compile.

**Does group A stand alone?** Yes, as far as reading shows.

- **A new `repo` binary does not change unit keys.** The key (`unitKeyV1`) is toolchain, rustc arguments, source bytes, dependency bytes, a short list of environment names and the determinism version. No version of `repo` is in it. No A patch touches the key code, the key policy, `.cargo/config.toml` or the toolchain. The one manifest and lock change (`reinstall-log-dependency.patch`) is in a crate of the `repo` binary only.
- **A does not need `freeze`** and must not run it. Norm builds compile the frozen tree; `.cargo/config.toml` and the compiler launcher come from live, and A changes neither.
- **B needs A:** `twins` uses the renderer of stage 2.
- **Proof to take after A:** run one norm that was green just before (`test-small`); every unit must be a hit.
- **Gap needed:** no norm run and no `repo cargo` command while A is applied, and best until `native-repo` is done: the TypeScript floor (10 %) is in force at once, the installed Rust floor (17.5 %) only after the build. A contract mismatch also makes the installed `repo` start a reinstall by itself. Running norms during the native build was not tried.

**What must be inside B for its rebuild to count as the final run:** every shared change, that is `decoder-close`, the registry rows, the weld, the design cases, stated zeros, arena, number classes. A change of a single norm can follow and costs that norm only. `freeze` also takes whatever else is in live, so live must compile at that moment.

Time: A about 1 hour (file steps seconds, native build 45 to 75 min). B file steps 3 s, `twins` and `freeze` not measured, then the rebuild.

## Disk that can go without costing a Rust rebuild (05:15, 29 to 33 GiB free)

| Size | What | Condition |
|---|---|---|
| 5.6 GiB | compact the image `.cache/b/d` (20.75 GiB on disk, 15.16 used) with `tooling-slot-scripts/compact-idle-image.ts .cache/b/d --go` | coordinator's word; nothing may start during the few seconds without the mount; refuses a held image |
| 1.6 GiB | `$TMPDIR/semio-repo/501` (`seals-*`, `plans-*`), nearly all older than a day | not verified who still reads them |
| 1.2 GiB | `~/Library/Application Support/semio/fleet/mesh/gate-transcripts` | logs of the fleet gate; the owner decides |
| 0.9 GiB | closure-content rows older than 3 days (of 2.5 GiB) | only through step `content-age` (A) and then the collection; costs test reruns for rows used again |
| 1.7 GiB | update and browser caches of other programs (Claude ShipIt 0.67, Mozilla 0.54, Codex 0.49) | the user's yes |
| 1.35 GiB | Rust toolchains other than the pinned one (1.94.0, stable, nightly) | not checked who uses them; so far agreed to stay |
| 2.5 GiB | scratch folder of the VDI 3805 session `/private/tmp/claude-501/s/407067208207` | after it is done |

Kept on purpose: `~/norm-frozen` (4.5), lane `p871e8` (9.1 on disk, 8.7 used), `p-16c1dec9` (3.9), `preserved-held` and `lost` (0.5 each), source recovery.

**This does not buy a new build lane.** With the installed 17.5 % floor a new lane wants about 49 GiB free; compaction and the other caches give about 36 to 40. `native-repo` therefore has to build in the existing idle lane, which is free in the gap (`lane-drop-norm.ts` makes room inside it; the dropped norm units come back from the store).

## Collisions and contradictions

1. **`stated-zeros` against `number-classes`** (EN 1993 and VDI 3805): 4 shared files of VDI 3805 (SQL, its test, two fixtures). After `stated-zeros` the class patch refuses them. The step now does what its own instructions say: excludes the refused norm and runs `ieee754-class-constraint.py --go`. Rehearsed with the DIN file left out: 50 files changed, no pin refused.
2. **`stated-zeros` is accepted** (coordinator, 04:16). It replaces `zoneZero`/`zoneZeroSource` of `en1998-schema-for-build-pause.md`, so the EN 1998 field plan has to drop them before `en1998-modal` can follow.
3. **Native build, twice named:** item 2 builds after stage 2, the lane section after its five patches. One build, after all tooling patches.
4. **"Stage 2, capacity and image growth apply cumulatively"** is no longer true (first table).
5. **Arena** is now the owner check of rustB (4 files and 52 test files) in B, not 621 call sites. The job batch stays in `--phase=after`.
6. **Hub copies "in the one schema generation":** they come from `repo components describe norm-energy`, a WebAssembly build. An earlier describe of five plugins hit its 360 min deadline. Moved after the pause.
7. **Idle compaction** is "none of mine, unknown" in item 4 and a named command in the coordinator additions. Not in the script: a real collection stays a decision by hand, and it has to happen before the native build if disk is wanted for it.
8. **EN 1995 rows alone** do not turn `oracle_wiring` green; the classes are a slot.
9. Item 1 of the coordinator additions is partly done: the DIN V 18599 rows are live. The two DIN EN 16798 rows had no apply script; the step `rows-din16798` writes them (not `co2-emission.bedroom`).
10. Two inputs live outside the ticket, in the EN 1999 session's notes folder under `~/Library/Application Support/Claude/side-session-notes/`: `en1999-weld-direction.tar.gz` and `en1995-registry-rows.py`. If that folder goes, two steps go with it. Their owners should copy them into the ticket (the script reads the path in `NOTES`).

## Per step: what it needs

| Steps | Needs repo binary | Schema generation | Rust to compile |
|---|---|---|---|
| image-growth, content-age, evict-host-last, first-wins, slow-fleet-cheap, cas-isolation | no | no | no |
| stage2, second-build, lane-wait, one-floor, queue-fields, ordering, red-fixes | `native-repo` afterwards | stage2 changes the twin renderer | yes, repo and framework |
| registry rows and tables | no | registry generator only | all norms rebuild |
| din18599, weld, q-factor, design cases, stated zeros, number classes | no | twins | yes, norms (number classes and design cases: all 15) |
| twins, twins-check | yes, the new one | yes | no |
| freeze | no | no | no |

No two file steps of one owner overlap in a way that breaks: all others apply cumulatively in the script's order. `second-build` and `stage2` share no file.

## Length of the pause

Estimate: **about 1 hour, if the native build succeeds at the first try.**

| Part | Time | Basis |
|---|---|---|
| All file steps, with the rehearsal before them | under 1 min | measured: 3 to 8 s apply, 18 s rehearsal |
| `native-repo` | 45 to 75 min | one successful reinstall took 43 min from snapshot to done (`reinstall-last.json`, 21 December). One cargo build on 22 December was cancelled after 75 min, waiting for a lane |
| `twins`, `twins-check`, `freeze` | not measured | expected to be minutes |

Risks that make it longer:

- **None of the Rust has been compiled.** Every compile error in stage 2 or the five patches costs a fix and another build.
- **Disk:** 33 GiB free at 05:02. The installed binary still has the 17.5 % Rust floor (about 40 GiB): it refuses a new lane, and the new 10 % floor only counts after the build it has to make. The build needs an idle existing lane or more free space. Free it before the pause.
- The norm patches are compiled only by the first norm runs after the pause, which rebuild all 15 norms (registry change): that is hours and not part of the figure.

## Rust of group A, read as a compiler would (05:30)

32 Rust files on a patched copy: all parse with `rustfmt +nightly-2026-07-20 --edition 2021`, no let chain. Changed signatures were searched for other callers, matches and struct literals, new names for their definitions, and every patched crate's `use` against its manifest. Not compiled.

**One certain build failure, fixed.** `stage2` restores `reinstall/📜️diagnostics` with `use semio_framework_filesystem_workspace`, but the live manifest of `semio-framework-repo-cli-build-request` has lost that dependency (HEAD has it; it is the only live manifest that dropped one against HEAD). New: `reinstall-log-dependency.patch` (manifest and `Cargo.lock`), step `stage2-dependency`.

**Places I am not sure of** (read as correct, only a compiler can say):

1. `🛤️session/🦀️.rs`, `port_for`: two different `Arc<concrete>` become `Arc<dyn Port>` through the return type inside `Ok(match …)`.
2. same file, `reclaim`: scoped thread over `Arc<dyn Port>` and `&Ask` (bounds `Send + Sync` found), and `declared` moved and given back inside the `loop`.
3. same file: the closures `port` and `write` have no written types.
4. `🛰️broker/🦀️.rs`, `serve`: the new early return in the admission loop (`drop(book)`, `leave`, `refuse`) beside the older borrows of `writer` and `owned`.
5. `🎫️gate/🚪️selection/learning.rs`: the closure `holder` must stay `Sync` through `&due`.
6. `🖼️image-shards/🦀️.rs`: `…["hostFloor"].take()` on a temporary inside `LazyLock::new`.
7. `🛰️protobuf/🦀️.rs`: one very long closure and `match`.

Code under `cfg(windows)` and test code were not checked for this (test code cannot fail the native build).

**The larger risk is not in the patches.** The installed binary was built from HEAD plus two patches in a staged copy, not from live. Live differs from HEAD in 688 framework `.rs` files (+6,108 / -58,674 lines), and at least two places that live lacks are only restored by `stage2`. A native build from live plus A has never compiled. A type check of `semio-framework-repo-cli` on a patched copy, in a gap, is the cheapest way to find the rest before the pause.

## Group A: the commands (none of them run)

Room in lane `p871e8` (16 GiB): **at least 10 GiB free inside it** before the native build. Basis: one release build of 6 December needed 10 GiB; not measured for today's 429 crates. It is a release build, so it reuses none of the debug output of the norm runs. At 05:30 the lane had 6 GiB free and 9 used; without the norm crates about 12 free (estimate). The installed binary still refuses a new lane (host floor about 40 GiB, 32 free) and a growth of this one.

```sh
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"
BUN=$(echo ~/Library/Caches/semio/runtimes/bun/90987a*/bun)
S=~/.local/share/semio/repo; B=~/build-pause/binary-before-a; L=.cache/b/r/m/u/l/p871e8

# 0. gap: no norm queue, no repo cargo; then keep the old binary (publishing retires old generations after 10 minutes)
GEN=$(/usr/bin/python3 -I -c 'import json,sys;print(json.load(open(sys.argv[1]))["generation"])' $S/current.json)
mkdir -p $B/g && cp -cRp $S/g/$GEN $B/g/ && cp -p $S/current.json $S/dispatch-native.json $B/ && cp -p ~/.local/bin/repo $B/repo-dispatcher

# 1. files (rehearses first); note the run folder it prints
"$BUN" "$T/build-pause.ts" --go --group=a --to=live-fixes

# 2. room
for n in din16798 din18599 din4108 en1990 en1991 en1992 en1993 en1994 en1995 en1996 en1997 en1998 en1999 iso16757 vdi3805; do "$BUN" "$T/lane-drop-norm.ts" p871e8 $n --go | tail -1; done
df -g $L        # Avail must be 10 or more

# 3. install, run directly so that progress shows (the script's command step prints only at the end)
SEMIO_OFFLOAD=never SEMIO_REMOTE_CACHE_UPLOAD=false SEMIO_FLEET_FETCH=off repo run repo-mcp:install 2>&1 | tee ~/build-pause/install-a.log
cat $S/current.json     # a new generation

# 4. proof: N = a norm that was green just before
sh "$T/norm-frozen-build.sh" $N test-small
```

Proof: same test counts as before and no unit compiled, here or on the fleet (`run-evaluation.py p871e8 <run id>` shows 0 for both). The second condition is what shows that A changed no key.

**Way back.** Build fails: the old binary stays active; take the files back (first line below) or fix and run step 3 again. New binary activated and failing: files first, because old binary and new contracts do not match and it would start a reinstall by itself, then the binary.

```sh
"$BUN" "$T/build-pause.ts" --undo=all --run=<run folder>
[ -d $S/g/$GEN ] || cp -cRp $B/g/$GEN $S/g/
cp -p $B/current.json $B/dispatch-native.json $S/ && cp -p $B/repo-dispatcher ~/.local/bin/repo
for f in dispatch.json dispatch-pending.json; do [ -e $S/$f ] && mv $S/$f $B/new-$f; done   # neither exists today
repo --help >/dev/null && cat $S/current.json
```

**The current binary** is `~/.local/share/semio/repo/g/245c3f090bcf5a13e81402905c8852acb3e193ad7132957bd0570e73e9ca6552/repo` (96,952,400 bytes, sha256 `1cd9af1e…`), with `repo-dispatch`, `pair.json`, `release-source.json` beside it; step 0 copies that folder to `~/build-pause/binary-before-a/g/`. The way back is read from the installation code (`selected()` in `🧬️generation/🦀️.rs`: `current.json` names the generation, `g/<generation>` holds it), not rehearsed. An install also writes `front/*.json` and agent profiles; these lines do not restore them.

## Disk actions of 05:30

- `.cache/b/d` not compacted: build processes were running.
- `$TMPDIR/semio-repo/501` (1.6 GiB, `plans-*`, `seals-*`, `start*`): the reader is the resident plan service, which bounds and evicts this cache itself (`enforceRuntimeCacheV1`). No open file. Nothing deleted: removing it by hand is a permanent deletion that only the user can allow.

## Type check of group A (05:45)

One command: `bun <ticket>/typecheck-a.ts`; `typecheck-a-arm.sh <queue output>` waits for the end of EN 1996 test-large first. It clones live to `~/typecheck-a` (201,772 files, 102 s), applies the 14 group A patches there (all went through) and checks `⌨️cli` with `--locked --release --keep-going --lib --bins`, without `-p` or features: the root package and targets of the install's preflight. Machine-local (`SEMIO_OFFLOAD=never`, no upload, no fleet fetch). It stops at 13 GiB in the lane, after 40 minutes, or in another lane. Errors are listed per file with the patch or last commit that owns it. Expected growth about 1 GiB, at most 2 (estimate from the lane's metadata sizes).

**What counts for the install: little.** `check` produces metadata, the link build needs code. The install also compiles in its own store, not in `p871e8`. On this Mac it most likely takes the native fallback (`cargo build --release --locked --bins` under `~/.cache/semio/native-fallback/`, then without a preflight and without the 10 GiB in a lane), inferred from the notice that the case-sensitive partition is unavailable; not verified, that folder does not exist yet. The fallback offloads and fetches from the fleet unless switched off, hence `SEMIO_OFFLOAD=never` in step 3. The installed binary itself was built by hand (`twinj-run.sh`), not by the install.

## Type check, first pass (06:06 to 06:14) and the fixes

exit 101 after 449 units with `--keep-going`; 7 errors in 3 crates, all in files no other patch touches. Lane 8 of 16 GiB afterwards. Fixes: `live-compile-fixes.patch` (step `live-fixes`, group A, after `red-fixes`).

| Crate | Errors | Cause | Last change of the file | Fix |
|---|---|---|---|---|
| `semio-framework-repo-run-record` | E0428 `message` defined twice | two additions merged: the public two-argument `message` (committed in 782) and 113 newer lines here with a private four-argument one (not in 782 or 783) | mtime 22 Dec 07:32 | private one renamed to `sentence` (7 calls) |
| `semio-framework-replica-engine-refresh` | E0425 `follow::content_standing` | the caller is in the version of 783; `🛬️engine-follow/🦀️.rs` here is older than commit 782 and lacks the function (and `record_replaced`), while it has its own newer `rolls_back_uncommitted` | follow 22 Dec 03:43, caller 22 Dec 20:42 | the function taken unchanged from commit 782 (theirs); nothing else |
| `semio-framework-repo-graph-producer` | E0432, E0433, E0277, E0599 (two sites) | `selected_source.rs` (untracked) and `pub mod selected_source` landed without the two dependencies; the lock never had them in any commit. The E0277/E0599 follow from the unresolved types (read, not proven) | module 20 Dec 11:01, manifest 21 Dec 14:10 | `semio-framework-filesystem-workspace` and `semio-framework-repo-library-build-graph` in manifest and `Cargo.lock`; neither reaches the producer, so no cycle |

**Is someone working on them now?** None of the files changed in the last nine hours, and `.cache/f/held-stale.jsonl` has only rows of 15 to 17 December for them. While this machine holds, newer work elsewhere is not visible here, so "nobody" cannot be proven. No owner is named by history: all commits carry the same author.

**Dependents not checked in the first pass** (read for missing manifest entries and for names used from the three crates; all present except the producer's two, fixed above; types are not proven by reading): replica `conflict-verbs`, `daemon`, `engine`, `join-verbs`, `store-verbs`, `verify-verbs`; repo `capacity-command`, `claim-command`, `cli`, `cli-command-tree`, `cli-fleet-command`, `cli-graph-reset`, `cli-leases-command`, `cli-replica-verbs`, `cli-resident-client`, `cli-session-command`, `cli-test-rust-command`, `dashboard`, `dashboard-terminal`, `dashboard-terminal-core`, `rust-change-command`, `scheduler-command`, `tool-process`, `typecheck-command` (all `semio-framework-…`).

Second pass: `bun <ticket>/typecheck-a.ts --sync` (rewrites only files that differ, paths unchanged, then the same check).

## Installation of group A, prepared (starts only on the coordinator's word): `sh <ticket>/install-a.sh --go`

It keeps the old binary in `~/build-pause/binary-before-a`, applies group A to live (`--to=live-lock`; rehearsed 06:30: all 15 steps of that time apply to today's live, undo leaves 0 files different), runs `repo run repo-mcp:install` with `SEMIO_OFFLOAD=never SEMIO_REMOTE_CACHE_UPLOAD=false SEMIO_FLEET_FETCH=off`, and prints the active generation. The way back is the one above. The queue stays at limit 0 from start to end: the patches change tooling that running norm runs read, and publishing replaces the binary.

**Where the build lands** (if the install takes the native fallback, inferred, not verified): `~/.cache/semio/native-fallback/<12 characters of the source digest>/` (`t` target, `b` build, `l` wrapper lane) and the unit store `~/.cache/semio/native-fallback/u`, on the same volume as the norm lane image. Its first output lines name the path; if it names a lane instead, the compiler partition was usable and the room needed is inside that lane (10 GiB).

**Disk.** Not measured for this path. Basis: one release build of 6 December needed 10 GiB (older, fewer crates, in a lane); the debug libraries of this closure extrapolate to only 0.6 GB (206 of 551 packages present), so 10 GiB is taken as the peak to plan for, not as a forecast. Norm runs grow their 16 GiB image on the same volume (EN 1996 test-large: 4.6 GiB from an empty lane). Rule in the script: **18 GiB free to start** (10 + 8), and it ends its own install if less than **8 GiB** stay free. Free at 06:28: 21 GiB.

## Second round of fixes and group B additions (07:13)

| Crate | Error (found by reading, a5aa) | Cause | Fix in `live-compile-fixes.patch` |
|---|---|---|---|
| `semio-framework-repo-cli-resident-client` | E0432 in `🩺️status/🪪️identity` | `use semio_framework_process_machine_state` although the manifest renames the dependency to `machine_state` | both `use` lines removed |
| `semio-framework-repo-cli` | `scheduler::prepare` called with a renew closure, `Broker::renew` | an older session file (19:19, derived from the form before 782) with a renew design whose scheduler and broker half is in no commit and no patch | not finished: back to the booking form of 782/783, which the live scheduler and its test have (a new grant starts a new broker) |
| dsl schema receive tests (test build) | module file missing | `bank.rs` moved to `🧪️tests/🗄️owned-receiving-pre733` | path corrected |

Group B now also has `stated-zeros-din18599`, `en1998-rules`, `stated-zeros-en1998`, `en1996-bounds-labels`, `iso16757-mounts` (already in live: writes nothing) and `outer-locks`; `en1998-fields` needs `en1999-weld`. Full rehearsal: nothing refused or blocked, undo leaves 0 files different. `rustB-audit.mjs` over a patched clone (`~/pause-audit`) of all 15 norms: one report, a false positive (`Option::get_or_insert_default`).

## Second pass, first attempt (07:12 to 07:16): nothing compiled

`cargo check --locked` ended with 101 on the lock. Live alone has the mismatch (`metadata --offline --locked` on live: 101): the manifest of `semio-renderer-wgpu-program-bridge` declares `semio-framework-io-base64`, the root `Cargo.lock` lacks the edge. `live-lock.patch` (one line, step `live-lock` in group A after `live-fixes`) adds it. `typecheck-a.ts` now runs `metadata --offline --locked` on the copy before every pass, `install-a.sh` on live before it builds. Restarted 07:20 beside the norm run.

## Accidental start of the installer (07:48:59)

I ran `install-a.sh` with an argument it ignored, meaning to check it. It kept the old binary in `~/build-pause/binary-before-a`, then `build-pause.ts --go` refused at its precondition (the norm queue is alive): no patch reached live, nothing was built. The backup is renamed to `binary-before-a.accident-0748`. The installer now runs only with `--go` and checks `metadata --locked` on live before it keeps anything and again before it builds.

## Pass 2 and 3 (07:49 to 07:54): group A type-checks

| Pass | Result | Error | Fix |
|---|---|---|---|
| 2 (07:49 to 07:51, lane p871e8) | exit 101 | E0603: `is_install` private, called by `semio-framework-repo-cli` (live code; HEAD had `pub`) | `pub` in `live-compile-fixes.patch` |
| 3 (07:52 to 07:54, lane p871e8) | exit 0, `--keep-going --lib --bins` | none | |

The copy held a stub manifest for `IconRenderHost/.../📤️export/📐️svg`, a crate another worker had named but not yet written (07:42); the `repo` binary does not depend on it. A new lane needs about 57 GB free, so a check beside a running norm unit waits without end; on an idle `p871e8` it is taken as `lru`.

## Before the installation (07:57)

**Length** (estimate): about 45 min, between 30 and 75. Basis: the last successful reinstall took 43 min from snapshot to done (`reinstall-last.json`, 21 December); about 450 units (the check of this closure), `repo` only, one machine. Patches and load checks: 1 to 2 min. One cargo build of 22 December was cancelled after 75 min waiting for a lane: `p871e8` must be idle.

**Lane room is the weak point**: `p871e8` has 7 GiB free (07:56), the plan figure for a release build is 10 GiB (not measured for today's closure), and the image cannot grow (`host-short`). `lane-drop-norm.ts` frees about 2 GB a finished norm.

**While it runs** (by reading, not tried): `repo` calls are served by the old binary; where a patched contract is one it does not read, it uses the one it embeds (`checkout::served`). Such a call may start a background reinstall of its own until the flight of our install holds its lock (seconds); that one would not carry `SEMIO_OFFLOAD=never`. Heavy compiles of the other sessions wait for memory; the norm queue is ended. A half-done edit in live that the capture takes in can fail the build. Activation switches `current.json`; running processes keep the old binary.

**Way back**, three lines (build failed: the first line only):

```sh
"$BUN" "$T/build-pause.ts" --undo=all --run="$(ls -d ~/build-pause/20[0-9]* | tail -1)"
S=~/.local/share/semio/repo B=~/build-pause/binary-before-a; cp -cRpn $B/g/. $S/g/; cp -p $B/current.json $B/dispatch-native.json $S/ && cp -p $B/repo-dispatcher ~/.local/bin/repo
for f in dispatch.json dispatch-pending.json; do [ -e $S/$f ] && mv $S/$f $B/new-$f; done; repo --help >/dev/null && cat $S/current.json
```

## One pause for both groups, after the first small runs of all norms (08:00)

Order in the gap: `lane-drop-norm.ts p871e8 en1996` and `en1995` (check what is there then), one `typecheck-a.ts` pass, `sh install-a.sh --go`, then group B. Until then `dry-run-watch.sh` repeats the dry run every 20 minutes; a step that stops applying goes to the norm session that owns it.

**Self-reinstall window (by reading `🔁️reinstall/🦀️.rs`): real.** A call of any session that meets a patched contract it does not read (the host-capacity policy in `lane-wait-lends` and `red-fixes`) takes `route`: opt-out, hand-off, lock held, a row younger than `automaticMinimumIntervalSeconds` (900, also embedded in the installed binary), recorded snapshot; with none of these it starts `repo run repo-mcp:install`. The opt-out variable is read from each caller's own environment, so setting it in our script would not bind other sessions. **Closed** in `install-a.sh`: before the patches it refuses if `reinstall.lock` is held, then writes a fresh row in `reinstall-last.json`; every stale call is then `debounced` until our explicit install holds the lock (explicit installs ignore the row). If the script stops early the row only debounces for 15 minutes: undo the patches within that time. The other automatic installer, the sidecar's green heal, waits 120 s after a contract change (`settleMilliseconds`).

Added after 09:07: steps `warden-private` and `publication-collector-memory` (group a). Last step of `install-a.sh`, only after exit 0: if `⚡️cache/implementation/contents/collected.json` still holds the date in 2100 (the workaround that pauses the content collection), write date 0 into it. The file is redated, not deleted. If the installation is not done or is undone, it stays as it is.
