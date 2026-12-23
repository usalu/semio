# The dependencies image needs 27,890 MiB free before it can be born

Read on the hub and over the mesh on 2026-12-23. Nothing was changed or landed for this.

## Why it asks for the full size

- The image is born by `hdiutil create -format UDRW` at 64 MiB and then stretched with `hdiutil resize` (`🍎️image/🤫️silence/🟦️.ts` `nativeImageSeededCreateArgumentsV1`, `🧹️cleanup/🎛️command/🟦️.ts:126`).
- Tested on the hub (macOS 27.3, 31 GiB free, scratch folder): that format **refuses** a size above the free bytes (`status 22, Invalid argument`). So the requirement is real, not caution.
- A first test of mine with a `SPARSE` image accepted 52 GiB with 32 GiB free. That was the wrong format. `ASIF` (`diskutil image create blank` / `resize`) also returned success for 52 GiB.
- Requirement: `needBytes.darwin` 29,177,675,776 (`budget/🔣️policy.json`, `dependencies`) plus 64 MiB, checked by `requireImageFitsHostV1` and again at creation.

## Smaller birth: not built

- An image keeps the size it was born with (`pinnedCapacityV1`).
- `growNativeImageV1`, which would stretch a whole image, has **no caller**. Only the unit-cache lane images grow today. The finding "born below its need" (`readyImageSmallFindingV1`) has no caller either.
- Connecting growth means: a quiet-moment caller, detach and holder checks, rewriting `image.json` and `fixed.dir`, the storage journal inside the image, and typed errors when it is full. That is more than 90 minutes with tests.
- The largest dependencies image on the fleet is **20.3 GB on g1-m08** (allocated bytes, so an upper bound of its content). An image born at about 16 GiB would be smaller than that. Others: g1-m16 3.3 GB, g1-m17 3.3 GB, g1-m14 and g1-m18 born but empty; the other answering machines have none.

## Lasting solution: ASIF

- Already written, not connected: `runNativeImageBirthV1` and `nativeImageBirthPlanV1` (`🍎️image/🪶️sparse/🔶️asif/🟦️.ts`) and `nativeImageBackingFormatPolicyV1` (`🍎️image/🪪️backing/🟦️.ts`, ASIF from Darwin 25, that is macOS 26) have no caller. Receipts and the image reader already accept `"format":"asif"`.
- The change: use that birth in `🧹️cleanup/🎛️command/🟦️.ts:126` instead of `create` + `resize`; then admit on what a first run writes (`diskRequirements.dependencies`, 6,144 MB) plus the stage disk floor (2 GiB or 1 % of the volume), and keep the nominal size. Where ASIF is not admitted (Darwin below 25), today's rule and typed refusal stay.
- Existing images can stay: a born image is never refused, and the format of an existing file is read from its header.
- Host ledger: a birth reserves at most 4 GiB and a born image is charged nothing; the dependencies image does not pass through it.
- Full host: the stage supervisor stops a running stage below max(2 GiB, 1 %) of host free space. Commands outside a stage have no such stop; to be covered before landing.
- Not yet known: whether `diskutil image resize` behaves the same on every worker, and the macOS version of the workers (the fleet records read here do not carry it; `sw_vers -productVersion` on a worker tells).
- Tests first: admission with 19,040 MiB free (the g1-m16 case), birth plan per Darwin version, refusal when full.

## Free space and the image, per machine (20:05 UTC)

Below 27,890 MiB free (matters only where the image is not born): m03 11,756, m14 15,047, m18 19,496, m13 20,531, m16 23,500, m20 24,138, m12 26,028 (offline), m08 26,687, m11 27,219. m08, m14, m16 and m18 already have the image.

## g1-m16

- Its recorded stage is `ready` and its dependencies image exists (3.3 GB, mounted). The 27,890/19,040 text still attached to its record is from the earlier failure. It does not need space for this image now.
- Nothing large is safe to delete by hand from what the hub can see: `worktree-source` (22.4 GB) is source; the images (`b/d` 3.3, `b/t` 1.1, `b/g` 0.9 GB) are live, mounted caches; the collect dry run offers 0.05 GB. 174 GB of the volume are not yet located (census 30 of 204 GiB).
- A read-only command for the person at g1-m16, to see what else is large:

```bash
du -xsh ~/Downloads ~/Library/Caches ~/Library/Developer ~/Documents 2>/dev/null | sort -h
```

## Correction after reading the open paths: connecting ASIF is not a one-call change

- A raw (UDRW) image file never changes size. An ASIF file grows as data is written.
- Many open and maintenance paths require the file size to equal the recorded or earlier size: `🧱️fixed/🟦️.ts` (lines 261, 316, 407 among others), `🧹️cleanup/🎛️command/🟦️.ts` (the receipt at line 352 records `size` and no `format`), `📁️directory/📈️grow/🟦️.ts:64`, `🧹️cleanup/🎛️command/📦️import/🟦️.ts`.
- `publication` and the backing reader already tolerate `"format":"asif"` without a size; the fixed-image opener and the command owner do not.
- The options that reach the birth are closed contracts, so a per-machine policy list needs a new field through several of them.
- Estimate: a change to the native image framework with its own tests and the hub proof (birth, mount, fill to the floor, detach, remount, kill while writing), several hours. A mistake breaks every image birth or open on the machines that run it.
