# ASIF images: policy, state, and what a switch would change

Measured 2026-12-22 on macOS 27.3 (Darwin 27.3.0).

## State
- `🪪️backing/🟦️.ts` sets the format policy to `asif` from Darwin 25 (macOS 26) on.
- The creator does not follow it. `🧹️cleanup/🎛️command/🟦️.ts` (action `create`) runs only the seeded `hdiutil create` (UDRW, "fixed" images).
- `runNativeImageBirthV1` / `nativeImageBirthPlanV1` (`🍎️image/🪶️sparse/🔶️asif`) work (one real birth gave a `shdw` file) but have no caller, neither today nor at 53df9fd9c7c, 95907161be5 or HEAD.
- The canary `🍎️image/🧪️tests/🔶️asif-fixed` is marked todo with this reason.

## How much the host gets back
Existing images are already sparse files; deleted blocks come back through trim.

| image | size GiB | allocated on host GiB | used inside GiB |
|---|---|---|---|
| `~/.l/3f08/x/p-16c1dec9/fixed.dmg` (compiler, ~12.3 GB) | 11.50 | 7.07 | 6.26 |
| `.cache/b/g/fixed.dmg` | 6.00 | 0.89 | 0.70 |
| `.cache/b/o/fixed.dmg` | 2.00 | 0.01 | 0.01 |

The compiler image could give back at most about 0.8 GiB. (`~/.l/3f08/x/p/fixed.dmg` reports 0.04 GiB allocated against 3.77 GiB used inside; not explained, not used here.)

Small-image comparison (1 GiB image, 256 MiB file plus 3000 files of 8 KiB, then delete; two runs):

| | UDRW | ASIF |
|---|---|---|
| write 256 MiB, fsync (s) | 0.87 / 0.21 | 0.39 / 0.10 |
| create 3000 files (s) | 0.27 / 0.62 | 0.30 / 0.60 |
| delete (s) | 0.19 / 0.23 | 0.17 / 0.20 |
| host allocation full (MiB) | 284 / 309 | 289 / 312 |
| host allocation 20 s after delete (MiB) | 28 / 28 | 33 / 34 |

- Space return: no gain. Both formats give the space back here.
- Speed: sequential write about twice as fast with ASIF, file creation and delete equal. Two runs on a warm, loaded host: indicative only.

## Crash safety
Not measured. ASIF keeps its own block map inside the file; UDRW is a plain block image. Before a switch: kill the attach process and force-detach during writes, then `diskutil verifyVolume`, for both formats.

## macOS versions
ASIF needs macOS 26 to create and attach; older systems cannot mount it. An ASIF image copied to an older Mac is unreadable there.

## Switching without losing content
- Only new images are born as ASIF. Existing images stay as they are; the format is read from each file header (`nativeImageBackingFormatOfFileV1`), so both live side by side.
- No conversion of existing images (conversion needs a second full copy on the host).
- Needed first: the creator calls the birth plan, image receipts accept the ASIF shape (size absent), and the crash test above.

## Recommendation
Low value for space, some for write speed. Build it only after the crash test.
