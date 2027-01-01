# 🧲️ Why `products` is free in the dry run and "in use" in the real run (1 January, 01:30)

**Answer.** The real run unmounts the image but does not detach it. Its own check afterwards finds the image still attached and keeps the partition, with the word "a live process holds files inside". Nobody holds anything.

## Read (`🕸️mesh/🚨️emergency/🟨️.mjs`)

1. The dry run stops before the second check (`would-remove` is written first). So it never sees this.
2. Real run, mounted image: `emergencyReleaseV1` calls `umount <device>` and ends helpers named `diskimages-helper` (`releaseCommands`). There is no `hdiutil detach`.
3. Then `safe(true)` asks `hdiutil info`. The image is still listed there, so it returns false.
4. Every false of that check (changed folder, mounts unknown, still attached, files unknown, leases unknown, lease, holder) is reported as `mesh.emergency-held`.

## Seen

- Images never go (`products`, `nx`, `diagnostics`), the plain folder `rust` always does: m03, m07, m10, m18, m20.
- g1-m07 after three real runs: image `p` there (3.9 GiB), but not mounted. Elsewhere later use has mounted it again (m10, m03).
- Hub, parts of the check run read-only: folder stamp steady, `hdiutil info` lists 7 images, among them a mounted one.

Inferred: that `umount` alone leaves the image attached on these Macs. Not tried on a throw-away image yet.

## What hangs on it (image folder `p` as published; it counts image and contents, so the real gain is less)

m02 10.5, m22 8.1, m06 6.6 (image alone), m10 6.0, m17 4.6, m07 3.9, m03 1.9 GiB.

## Cure (stage, TypeScript tools, no mesh release needed for the collector: it imports the live source)

1. macOS: detach the whole device (`hdiutil detach <device>`, never with force) instead of `umount`; wait until `hdiutil info` no longer lists it.
2. An image that is attached but not mounted is detached the same way, when nobody holds it.
3. Each reason gets its own word; "a live process holds files inside" only with the process named.
4. The dry run goes through the same check, without the release, and says what it cannot foresee.
5. Tests: a throw-away image mounted, unmounted-but-attached, held by a process; each in both languages.

Open: the same file also drives the emergency clearing of the installed mesh; that copy changes only with a mesh release.

## Proven and built (1 January, 01:45)

- Throw-away image of 12 MB on the hub (macOS 27.3.1): after `umount` it stays attached, the helper `diskimages-helper` lives on and ignores SIGTERM for 20 s; `hdiutil detach` frees it at once.
- So two cases: mounted (the release gives up after 20 s and leaves it attached), and attached without a mount (every later run says "in use").
- **Stage `a-clearing-detaches-its-own-image-stage`, bd1f2a3b…, 5 files,** only in the collector class: it detaches the partition's own image before the collection, never by force, only when no live process and no live lease holds it. By hand: 5 and 4 tests green; without the detaching 1 red; on real images: idle goes, unmounted-but-attached goes, open file stays.
- `emergency-detaches-its-image-FOR-MESH-RELEASE-stage`: the same cure inside the emergency tier, for the next mesh release. Do not land alone (reach: STOP, worktree 2).
- **Five tests of `🚨️emergency/🧪️tests/🟦️.ts` are red on live without any change of mine:** set aside while mounted; unmounts and removes at once; retired sibling still mounted; ends blocking work below the critical floor (two). To be judged with the mesh release.

## My mistake, 01:32

While preparing a trial folder I deleted the live file `🧱️repository-partitions/🧪️tests/🟦️.ts`: the folder in the trial copy was a link to live. Restored after about a minute, byte for byte (8a46b448ab0d); no deletion was sent, three Macs checked whole. Rule: in a mirror, replace linked folders by real ones first, and check with `pwd -P` before every `rm` or `cp`.

## After the review by remote-exec (1 January): sum 8fd7db20…, 6 files, since 02:05 replaced by 73ab54a3… (ends no process; see emergency-stop-frees-nothing-2027-01-01.md) (bd1f2a3b… is void)

- **A, a real hole:** the device number came from an old list; macOS can give it to another image meanwhile. Now `detachDiskImageV1` (`💿️image-detach`) reads the list anew right before each detach. Proven: with only that check removed, the test is red.
- **B:** only the partitions the collection is about to take lose their image, in its order, until the target is reached (by the plan's estimated bytes).
- **C:** each detach and refusal is reported in English and German; the time limit holds between steps.
- By hand: 5 + 4 tests green, three trials with real images as before. Official tests queued, types open (`repo stage typecheck` fails on live: named import in `🧩️change-group/🟦️.ts` line 12; told change-sets and fast-landings).

Open, not in this stage:
1. The emergency tier of the mesh itself unmounts without detaching and so makes the same state again (mesh release; draft `emergency-detaches-its-image-FOR-MESH-RELEASE-stage`, which has hole A too and must be rewritten with the same function).
2. Partitions already set aside (`birth-…`) with an attached image are not covered.
3. A build that sees the volume mounted but holds no file and no lease yet can fail when the image goes; nothing is lost, the partition can be rebuilt.
4. Before the first real run on a worker: see whether `diskimagesiod` appears among the open files of such an image; only `diskimages-helper` counts as a helper.

## Second look by remote-exec: nothing against landing (8fd7db20…)

- **`diskimagesiod`, measured on the hub (27.3.1):** six run, as the system user `_diskimagesiod`; `lsof` as an ordinary user shows none of them on the seven attached images. Inferred for the workers: not seen either, unless the collector runs as root there. If it is seen, the partition stays ("in use"): no harm, only no gain. The first real run tells.
- **Next stage, found by reading, never seen:** a set-aside partition (`birth-…`) that still has an attached image is counted as freed but never goes, and smaller ones are then left as "not needed". Cure: detach those too. My saved results of the class on seven Macs name no such folder (they list only what was reported).
- **First real run:** g1-m10 or g1-m22, between two pieces, not g1-m07.
- Types: in the lane of fast-landings after 03:00. Do not start `types-small.sh` beside it.
- `repo stage` and `repo land` cannot load in any tool with gate step 3; "ends at once with the message about `messages`" means NOT RUN, not red. Cure: `change-command-loads-when-promoted-2-stage` (587b57eb…). `cure-reaches-every-mac.py` names the Macs as they promote after its landing.

## BEFORE THE LANDING: stop `clear-between-pieces.py`

The watcher calls the same class (`repository-partitions`) on g1-m07, m10 and m22. Once a Mac has the new tool, the watcher would clear `products` and `nx` too, and could make the first real run by itself, even on g1-m07. Order:
1. Stop the watcher (my own process; since 03:19 on 1 January pid 47803, check the command line first).
2. Land in two steps, wait until the Mac has promoted its tool.
3. First real run by hand on g1-m10 or g1-m22, between two pieces, fresh dry run right before.
4. Measure the room after five minutes, not at once (g1-m07: 5.6 GiB cleared at 01:43:21; +0.3 at 01:45:32, +3.2 at 01:46:57).
5. Start the watcher again only when `play`'s next piece has gone well there.
