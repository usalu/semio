# 🚨️ Below the critical floor the emergency stop ends work and frees nothing (1 January 2027)

## Answer
Both. The five tests are outdated, **and** the emergency stop does not work where a partition lies in a disk image: it ends the Mac's own build, unmounts the volume, and then keeps everything.

## Measured on the hub (live code, real processes of mine, throw-away folders, only the free space faked as 1 GiB)
| Case | What the tool did | Result |
|---|---|---|
| no image, own build work holds a file | SIGTERM, work ended | partition removed, works |
| mounted image, own build work holds a file | SIGTERM, work ended, volume unmounted | **kept as "in use", image still attached, 0 bytes freed** |
| mounted image, own build work only stands inside | the same | **the same** |

The message names as holder the process the tool has just ended. Cause: the same as in `why-products-never-goes-2027-01-01.md`: `umount` leaves the image attached. After that the partition counts as in use in every later run too.

## When it happens
Below the critical floor: 2 % of the volume, at most 4 GiB. It concerns the collect of the mesh (gate) and the collector class `repository-partitions`; the class passes no volume size, so there the floor is always 4 GiB. Inferred: the installed mesh of the Macs has the same text (commit d9a463a0f42, 21 December); not compared Mac by Mac.

## The five red tests (by reading; to be proven when they are rewritten)
1. "still mounted volume is set aside": expects the folder renamed while mounted; the code no longer renames a mounted one.
2. "unmounts and is removed at once": its fake world keeps a stranger on the image; the code rightly keeps the partition.
3. "retired sibling still mounted": the fake mount stays listed after the unmount.
4. "blocking work is ended and the partition goes": the ended process stays in the fake list of open files; the code asks again. With a real process it works (first row).
5. "only its working directory": a foreign shell stands inside too; the code ends nothing then, which is right, since the unmount would fail anyway.
No test has an image that stays attached; that is why nobody saw it.

## My own runs below 4 GiB
g1-m20 on 31 December 22:17:56 (3.8 GiB noted before; 2.53 GiB of `rust` went) and probably 22:26:18, perhaps g1-m03 on 1 January 01:21:34 (free space at that minute not recorded here). All kept `products` and `diagnostics` as "held". That is the same word for "nobody was ended" and "somebody was ended and nothing came free"; the class drops the record of ended processes. So it is **possible, not shown,** that these runs ended a build there.

## From now on
- No real run of `repository-partitions` below 4 GiB free, on any Mac, until this is cured. That suspends the standing words "g1-m20 below 4 GiB" and "g1-m03 below 3 GiB".

## Cure (next stage)
1. Detach the image (`💿️image-detach`, by image and fresh listing, never by force) in place of the bare `umount`.
2. Do not end anybody's work unless the partition can go afterwards: image known, every other holder ended too.
3. The class reports each process it ended, in English and German.
4. The five tests rewritten, and a case with an image that stays attached.
The file `🚨️emergency/🟨️.mjs` also lives in the installed mesh: the part for the gate needs a mesh release; the collector part follows the promoted tool.

## Correction and state, 02:06 (replaces "Cure" above)

- **Overlooked before: `mesh-42-stage` already removes the ending of processes for space** (test "no process is ever ended for space: at 1 GiB free …") and replaces the five outdated tests. It waits for the user ("ONLY AFTER 59"). So no mesh release of its own is needed for that.
- **Still missing in mesh 42:** the image is not detached after the unmount, so a mounted, idle partition still frees nothing there. To prepare as a stage on top of mesh 42, with the mesh's own `🛡️detach/🟨️.mjs`. The draft `emergency-detaches-its-image-FOR-MESH-RELEASE-stage` is built on live and has the device-number hole: rewrite, do not use.
- **The collector class** ends nobody from the stage `a-clearing-detaches-its-own-image-stage` on, now sum **73ab54a3…** (8fd7db20… is void): it hands the emergency tier no process table. Test at 1 GiB free: no signal, no unmount, no detach; red without the line.
- After that is live, the limit of 4 GiB for real runs can be asked about again.
