# So that it runs fast when the Macs are idle again

1 January 2027, first version 06:05, this one 09:02. Figures from the carried jobs of the night (172 results, 31 December 15:00 to 1 January 06:00), by `mechanism-figures.py`, `miss-roots.py` and `lock-drift.py` in this folder. They read logs and lock files only and can be run again at any time.

**The largest gain is none of the five points by itself: what is built for one call often cannot serve the next, because the workspaces lock different versions and each call switches on its own features** (see b).

| | Today | Aim | Next stage |
|---|---|---|---|
| **a** Giving way without loss | 92 % of the units of 21 stopped jobs were stored (3,761 of 4,074). The loss is time: a job that begins again takes up to 10 minutes to be where it was | a stopped job is back at its place in under 1 minute on the same Mac, under 3 on another | `a-stopped-job-finds-its-lane-again` |
| **b** Found by any Mac | 15,324 units compiled, 67,204 from the cache (81 %). Of 7,507 misses with a reason only 282 are causes, the rest follow from them | one set of third-party versions for all workspaces; the hub takes its shared local crates from what the root built | `one-version-for-all-locks` |
| **c** Booking by measured need | 15 of 172 jobs ended for memory: 8,673 of 48,385 seconds, 18 %. A link needs 3.4 to 4.7 GB, and nobody books more only for its end | no job ended for memory it could have named before | `a-lent-unit-can-grow-natively` (exists, compiles), then release |
| **d** Inputs above 100 MB | 137 MB did not reach a Mac in two tries | 300 MB in under 3 minutes, on a loaded hub too | `a-large-input-goes-in-pieces` |
| **e** Start in seconds | median 36 s until the command, 25 s more until the first crate; sending a folder takes a median of 20 s, a tenth over 90 s | 15 s from free Mac to first crate, when the source is known | `a-known-source-is-not-read-again` |
| **f** Restoring, found by play | one crate after the other: 13 minutes for 1,000 crates on a full Mac, 4 to 10 a second on a calm one; 430 of them only for the describing tool, 3 minutes in every component | 30 a second; the finished tool in one piece | `a-finished-tool-comes-from-the-store`, mine; then many restores at once |

## a. Giving way without loss

- **What is built stays.** Each unit goes to the shared store when it is finished. The missing 8 % were being compiled or uploaded when the job was stopped.
- **What is lost is the lane.** Every carried job begins in a fresh one, so the next one restores everything again, 4 to 10 units a second on a calm Mac and far fewer on a full one. Example: the hub's program had 470 crates after 673 s, 676 on the next Mac after 652 s, and 171 after three minutes of the third.
- **Stage:** keep the lane of a stopped job for a limited time (say 30 minutes, and only with enough disk), named by the source's digest; the next job with the same digest on that Mac takes it over. Builds on the two lane stages that are live since 08:48:43, since these decide which lane belongs to whom.

## b. Every unit is found by any Mac

- **The macro repair holds:** since 00:13:58 the same source gives the same keys on g1-m07, m10 and m22. In one and the same piece only 52 units were missed twice, all before the repair.
- **The largest cause left is the lock files.** 193 lock files; `serde` stands at 1.0.228 in 123, at 1.0.229 in 63 (a version since withdrawn from crates.io), at 1.0.230 in 6.
- **Corrected:** an earlier version said that 4,250 of the hub's 4,560 local crates could not come from the root. That overstated it: only 847 of them are in the root's workspace at all. Of these 847, 60 have the same third-party crates below them today.
- **Few crates do most of it:** with `serde` (three crates, and the `syn` it brings) and `allocator-api2` on one version in both, 462 of the 847 would be equal. Four lines in two locks instead of 144.
- **Laid:** `root-and-hub-share-their-serde-stage` (d455ffea…), both locks, only newer versions, accepted by the resolver; not compiled. Live's hub lock lacked one line from 06:14 to 06:58 (nest needs `semio-framework-pack`); its author has sent it since, so the stage is laid anew after that and after palette.
- Hub and `✏️s` have 2,945 local crates in common, 267 of them equal. 25 crates on the newer version make it 897; more versions do not help. The other 2,048 differ in major versions or in crates only one side has, which only manifests can change.
- **Stage:** first `root-and-hub-share-their-serde`, the newer version on both sides; taking the root's older ones would have put older `rustls` and `hyper` into the hub. Then a check at the gate that refuses a new difference without a reason. To be landed when nobody works, since it makes everything above serde new once.
- **The second cause: which packages a job asks for.** `whole-53-hub-2` compiled 701 units; 615 of them had been missed and compiled minutes before by `-1`, from the same folder and the same lock, only for other packages. Cargo joins the features of the packages named in one call, so `serde_core` and others come out differently, and all above them too. An earlier version of this page said features play no part, because no miss names them. That was wrong: the crate with the other features is found, as it was built like that before, and its users then differ "in a dependency".
- **Cost tonight** (`drift-minutes.py`, computed): other workspace about 75 of 232 minutes of all checks (3,662 of 7,623 units); same folder, other packages about 33 minutes (1,630 units). The two overlap, they are not to be added. Play's builds are not in it, they all ran in one workspace.
- **Stage for the second cause:** one fixed set of features per workspace, whatever is asked for. Cargo has a setting for that on nightly (`resolver.feature-unification`, value `workspace`). Tried on three tiny crates with the repository's own toolchain, by Cargo's plan alone: the shared crate has the same features whichever package is asked for. For our real packages not shown yet: the hub has not the crates Cargo needs for the plan, and nothing was fetched for it. It needs one run on a Mac. Its price: a feature that drags in a red crate, as `sync` did tonight, then stands in the way of everybody.
- **Not tried:** whether equal versions and equal features together are enough between root and hub.

## c. Booking by the measured need

- Peaks the Macs named: libraries 1.6 to 4.1 GB (43 units, median 2.3), links 4.2 and 4.7 GB.
- A check with one compiler was declared at 1,536 MB; the hub's needed 1,734 MB for all its processes and was ended by the Mac. The table needs the larger figure for large workspaces.
- A job must book its largest step from the start, since it cannot grow. The native stage for that compiles; two old test files have to be mended before its own tests can run.
- **What the growth needs to reach the Macs:** a native release, and with it the second build of the sync, since both are one program. So not before the sync is safe.
- **What helps without one: two jobs instead of one.** The first builds everything below the last step and books 2,500 MB for its 10 to 20 minutes; the second builds the last library and the link and books 4,700 MB for 2 to 4 minutes. Everything between them goes through the shared store. It needs the distributor only, no landing. Condition: both must ask for the same features, or the second finds nothing of the first (see b). `play-pre-stdio-cad` stands ready in the pool as the trial.
- Booking the last step from the start is done already for play (4,000 MB). It avoids the loss at the end, but only two Macs of 16 GB can grant it.

## d. Inputs above 100 MB

- The command has 120 s for its upload whatever the size (`🧰️command/🧬️schema/🔣️.json`, `uploadMilliseconds`).
- Single writes ended at 49 to 50 s. The store's client allows 60 s for a request by default (`🗄️content/🟦️.ts:151`). That this is the cut is inferred, not shown.
- **Stage:** large inputs in pieces of 16 MB, each with its own time, continued after a break; the limit as a least rate, not a fixed time.

## e. Start in seconds

- From the command to an accepted job: median 10 s. That is good.
- **The source is read again for each job:** about 92,000 files. Named by its digest instead of its folder, this step is gone; done for most of the night by hand.
- On the worker, capturing the source takes another 10 to 15 s before Cargo starts.
- Waiting for memory is part of the 36 s: a tenth of the jobs waited over four minutes.
- **Stage:** the distributor knows the digest of an unchanged folder by itself, and the next job's source is sent while the last one still runs.

## What else the night showed

- **The project graph and the jobs fight for the same memory.** An earlier version said every second unit of the graph was worked out twice. Withdrawn: a repeated line in the lists also means that a stored result was accepted. By the pools' own counters all Macs together computed 6 projects from 08:21 to 08:51 and 313 from 08:51 to 09:21, so the pace swings with the day; lower bounds, since landings restart the pools. How many are left is not known: the pools' own total adds up overlapping lists.
- **The disk decides which Mac takes part.** g1-m07 stood still for hours at 9 GiB. worker-readiness's stage frees some 4 GiB there.

## Order, by play's count of lost minutes

Play counted 568 Mac minutes in its own tries (`what-slowed-play-2027-01-01.md` in the shared notes).

0. **For the sync's second build:** `a-carried-build-returns-its-programs-2`, **live since 07:38:34**. Not proven yet: a tiny program waits for a calm g1-m10.
1. **Jobs take their lanes along** (up to 220 minutes with the disk that stays full): `…-with-it-5` and `…-all-its-lanes-7`, **live since 08:48:43**. Not proven yet on a Mac: the same tiny job shows it. Then the lane that is found again after a stop.
2. **The last step gets its memory** (140 minutes): two jobs instead of one, now; growing grants with the native release.
3. **Smaller last crates** (68 minutes): lean-builds, after the lock change.
4. **The describing tool from the store** (39 minutes): laid, `a-finished-tool-comes-from-the-store-stage` (f01e1d3f…, 15 files), in the light line; nothing of it has run yet but its Python models. The key is computed by each Mac from every file the tool is built from, tests included, so one changed file means a build as today.
5. **One set of versions, one set of features** (75 and 33 minutes of the checks, overlapping; for builds not counted): the pair root and hub first. It gains most in the long run, since it serves people's builds too, and costs everybody one full compile. So only when nobody works. The graph does not depend on the lock files as far as a sample of 106 results shows (lean-builds), so its read need not wait.
6. Known digest and early sending (41 minutes), then large inputs in pieces.
