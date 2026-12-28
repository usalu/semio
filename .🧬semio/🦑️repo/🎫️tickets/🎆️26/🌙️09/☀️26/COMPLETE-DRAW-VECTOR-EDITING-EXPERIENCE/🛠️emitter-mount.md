# 🛠️ The descriptor emitter is "not published" on the next start

## Cause (by reading)
The emitter is published into the `products` partition, and reused when its recorded inputs are unchanged. `ensureFreshDescriptorEmitterV1` first asks whether the published files exist, with a plain `lstat` below the partition root, **without opening the store**. The partition is a disk image that is mounted only while a store is open. Unmounted, the folder is empty, so the answer is "missing" and the emitter is built again (25 to 40 minutes).

Seen: at 08:12 `.cache/b/p/m` was empty and unmounted; at about 07:20 the same image held `browser/prototype/tools/descriptor-emitter` (95 MB).

## Change
`🧾️edits/emitter-mount.json`: the absence check runs inside `withRepositoryCacheStoreV1(…, "products", …)`, which mounts the image. One line in `🖨️describe/🛠️emitter/🟦️.ts` (every start loads it). Not run.

## How to see it worked
The start log no longer says `Descriptor emitter is not published`; it says nothing, or names the changed input.

## Not done
The emitter is not yet in the input store (`.cache/f/inputs`). That would also survive the collector evicting it from the `products` image; it needs the emitter's compiler receipt as the source list and is worth doing only if this change does not stop the rebuilds.

## 2026-12-24 correction

The first form put `withRepositoryCacheStoreV1` into the body of `ensureFreshDescriptorEmitterV1`, which `🥾️prerequisite/🧪️tests` forbids (rank-2 tool singleton must not wait under a rank-7 mapping). The mount now lives in `descriptorEmitterUnpublishedV1`, released before the prerequisite is built. Seen on a copy: the prerequisite test failed with the first form.

## 24 Dec 12:17: taken out of the tree

`components describe draw` failed with `Actual inherited control restriction required`: the inspection runs inside a parent cache store there, and the new store opening got a control that does not inherit the parent restrictions. Both edits are reverted and the list is out of `apply-after-picture.py` and the joint check. The original problem (unmounted products image reads as absent, emitter rebuilt) stays open.
