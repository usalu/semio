# A stage overlay the journal cannot vouch for is cloned anew (30 December)

Stage: `~/.local/share/semio/stage-overlay-is-cloned-anew-stage` (after: none; 16 files; `stage-reach.py`: clean).
Timing stage (never land): `~/.local/share/semio/stage-overlay-is-cloned-anew-timing-stage`.

## What it does

Only when the change journal cannot vouch (or there is no journal) AND the host can clone (probed on an empty file):

1. The old copy is set aside unread (`trash-pool-N-<6 hex>`); no listing, no walk of it.
2. Every live top folder is cloned member by member to depth 2 (`clonefile` with `CLONE_NOFOLLOW`); left-out folders stay empty, folders the journal excludes are linked, and neither is walked.
3. Beside the rest of the build, one process per top folder walks live for inodes whose change time is at or after that folder's clone (minus 1 s).
4. After the build: a changed folder whose parent also changed is cloned and walked again (at most 3 rounds), other changed folders get their member names corrected, changed files are copied again, dependency and build folders are linked, the stage is applied again, recopied and sampled files are compared by SHA-256.
5. The set-aside copy is removed after the run by a detached process through the one trash removal of the stage sweep.

A journal that vouches keeps today's path. So do a host that cannot clone (Linux, Windows, a clone port that fails or throws) and a disk below the host floor, each with one sentence in English or German. A clone refused for one folder leaves that folder to the walk.

## Why the clone may be trusted where the journal may not

The journal is a report of events, which macOS can drop without saying so: a missing row proves nothing. The clone is the content of the file system, taken by the kernel from the folders; nothing of the old copy survives in it; and what changed afterwards is read from the change time in each inode, which every write and rename sets and no program can set back (restoring size and modification time does not hide a write).

## Guarantees against today

| | Today | With the stage |
|---|---|---|
| Left over from the last run | listed, taken back, proven | the copy is thrown away: stronger |
| A change of live during the build | not seen once the walk passed the file (window of minutes) | seen if made before the look passed it: stronger |
| A folder renamed into a cloned one's place | same window | cloned again (parent and folder changed): covered, tested |
| Proof of a first build | every tracked path: size; 1 of 200: SHA-256 (needs git listing and journal) | untouched since the clone = identical by the kernel's copy; every changed file compared; 1 of 200 unchanged compared (a clone that lies is refused, tested). No size comparison of every tracked path: weaker in coverage, the argument above replaces it |
| Left open | | a change moved to an already walked folder while the look runs; a change after the look passed (as today); a clock set back by more than 1 s during a build |
| Cancellation | between entries | between members of depth 2; one `clonefile` call cannot be interrupted |
| Dependency links of cloned folders | relinked by a walk of every folder | kept exactly as live holds them, no walk; no list of package folders is kept, so a later journal build looks at all of them |

## Measured on the hub (`overlay-by-clone-timing.sh`, 19:17 to 20:06, load 70 to 78)

| Step | Overlay ready | Whole step | user | sys | Test |
|---|---|---|---|---|---|
| 1 stage, empty base | 270.5 s | 305 s | 7.6 s | 59.4 s | did not start |
| 2 live's way, typical run | 1,056 s (listing 274, then 779) | 1,073 s | 15.3 s | 94.4 s | 1 passed |
| 3 stage, typical run | 235.7 s | 257 s | 7.5 s | 55.2 s | did not start |
| removal of the one set-aside copy, `nice 19` | | **942 s** | 19.1 s | **118.3 s** | |

- **The system time is not lowered when the removal is counted:** 55 + 118 = 173 s against 94 s of live's way. The run itself is faster and the removal never holds the slot (a detached process after the overlay is given back), but it takes 16 minutes and more processor time in the system than what it replaces.
- Step 3 found **5 files** changed while the copy was taken (first a `private.rs` below `✏️s/🔌️plugins/🗄️stdio`, no folder cloned again). They were copied again by the repair's loop over the changed files of the walk. Tested by "written after its folder is cloned" and "written in place with the same size and time after the clone".
- Steps 1 and 3 could not start their test because the scratch code copy was incomplete (`toolRootV1` walks up to `MODULE.bazel`, which it lacked, so the pin beside it was never read). Set-up, not stage. `rust-toolchain.toml` was added between step 1 and 3 and was not enough.

Phases of step 3 (s): start 10, clones 15 / 3.3 / 10.7, root files and `.cache` mirror 40, `.🧬semio` walked 82, dependencies 2 + 69, repair 11.

## The proof run (20:17, load 68): the stage's own clone tests in an overlay

`overlay-by-clone-one-run.sh`: **30 passed, 0 failed, exit 0**; overlay ready after 133.1 s (142 s from process start); whole step 241.8 s real, 10.7 s user, 52.6 s sys, peak 475 MB. Phases (s): start 9; clones `✏️s` 18.8, `.🧬semio` 1.3, `🌎️hub` 3, `🧰️framework` 10.9; `.cache` mirror, root files, manifests 22; dependencies 2.2 + 26.4; repair 46 (11 in step 3; my own `rm -rf` of the disk measurement ran beside this step, the cause is not separated). The overlay held the stage's last text; the code that built it was the text before the last change (disk floor, repair loop).

## Changed after these steps

- `.🧬semio` is cloned around its left-out and linked folders instead of walked.
- Cloned folders are not walked again for dependency links.
- Each walk prints its own duration.

The aim of 90 s is **not shown**; by the main session's rule no further work goes into it (the light mirror does the small stage in 82 s).

## Disk

- One copy, measured by free blocks while others wrote (`overlay-by-clone-disk.py`): cloning `✏️s` (264,208 entries) free fell 136 MiB, in an equal interval without a clone 132 MiB; `🧰️framework` (121,992 entries) free rose 90 MiB, without a clone it fell 205 MiB. So one copy is below the noise of this disk (the main session's probe: about 31 MiB for a framework clone). No idle moment existed; the set-aside copy beside the new one was not measured apart.
- Removing (`rm -rf`): `✏️s` 458 s (64 s system), `🧰️framework` 192 s (24 s system). The stage's remover: 942 s (118 s system) for a whole set-aside copy. It never holds the slot.
- The set-aside copy is a rename: nothing more until the new copy is made; then two copies stand side by side until the removal ends.
- **Broken-off run** (killed, power off): the next run of that pool slot sets the half copy aside and, after giving the overlay back, starts the remover for every `trash-…` of the base (tested: killed while cloning). Without a next run, the idle cache collector and the disk emergency take the trash as they do today; a half `pool-N` stays until its slot is taken, as today.
- **Disk short:** below the existing host floor (`📦️budget` `hostFloor`: 10 % of the volume, at least 16 GiB, at most 32 GiB; 32 GiB on the hub, the bell rings at 30) no new copy is cloned, today's way runs, one sentence says why. No new number. The floor is asked before a copy, it does not stop one that has begun.

## A repair never goes on with a stale copy

Every copied path is compared with live and copied again while it differs, at most 3 rounds; then the run is refused before its body. A repair that cannot copy (unreadable file) ends the run. A sampled file live left alone that differs in the copy is never repaired: refused. A bound `<top>/node_modules` is never touched by the repair (without that guard a dependency renewal during a run would have replaced the binding by a link to live: found while writing these tests, fixed).

## The lease file that is a symbolic link (`🧺️fleet-collect`, "worker overlay custody")

- Read: every `.cache/**/.snapshot-leases/<hash>.sqlite` at depth 3 is a link to live in an overlay (seen in `pool-0`: `.cache/scratch/.snapshot-leases`), made by `landMirrorDirectoriesV1(.cache, 3)`.
- This stage does not change that mirror, so it does not cure it: a freshly built overlay links every lease database live holds then.
- Not reproduced: the test passes in a framework copy with live's `.cache` mirrored the same way (twice, once with TMPDIR below the mirrored `.cache/scratch`). Which database the failing run met is not known.
- Outside this stage, proposed: the mirror never links a lease database (withhold `.snapshot-leases` folders in `overlay.withheld`, or make their folders real and empty).

## A fault found on the way

Live's `cloneTreeV1` passes flag 0 to `clonefile`, which follows a source that is a link (test red on live). The stage passes `CLONE_NOFOLLOW`.

## Overlap with other stages

`copies-have-their-own-nx-folder-stage` (`🪟️overlay/🟦️.ts`), `stage-typecheck-on-workers-stage`, `typecheck-stage-changed-files-only-stage`, `stage-types-joined-CHECK-stage` (`🎭️stage-run/🟦️.ts`): whoever lands second rebases.

## Tests (Bun, `bounded.py` with the live checkout closed to writing)

| Run | Stage text | Result |
|---|---|---|
| `🐑️clone/🧪️tests` on live's text, framework copy | first 21 cases | exit 1: 15 red, 6 green |
| `🐑️clone/🧪️tests` in a real overlay (proof run) | last, 30 cases | exit 0: 30 of 30 |
| seven stage-run files, framework copy | before the last change | exit 1: 55 of 56; SIGTERM within 2 s red, red on live too |
| by `parallel-stage-test.sh`, red and green | last | **no result**: stopped before any test ran (hub's sync ended by its watchdog) |
| `tsc` over the changed files | first | **no verdict**: ended at 3,072 MB |

Not run on the last text: `pool`, `interrupted-run`, `nested-dependencies`, `workspace-imports`, `images`, `stage-run`; the 9 new cases red on live; `lock` (the `stage-sweep` test is on the banned list), `fleet`, `cargo`, `residue`, land overlay tests; types; Windows and Linux hosts (simulated through the clone port only).

Old tests changed by the stage: three that specify the walk say `cloneTree:()=>false`; the pool law "nothing of the first" waits 1.1 s after laying its live tree; the deaf-journal law accepts "cloned anew"; the pool scene declares an ample disk.

## Left on the hub (stopped on the main session's word, to be cleared when allowed)

`~/.l/oc-anew` (`pool-0`, `trash-pool-0-319225` partly removed, `trash-pool-0-6e7ebf`), `scratchpad/oc-anew/full`, `bounded-mirrors/stage-overlay-is-cloned-anew-red-CHECK-ONLY-stage`, the stages `…-red-CHECK-ONLY-stage` and `…-timing-stage`. Clearing: `overlay-by-clone-clear.sh <full copy>` under `no-write-to-live.sh`.
