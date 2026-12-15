# Draft: a fixture cleanup never detaches a volume it did not attach (freeze since 22:01, not applied)

Finding (hypothesis from reading, not reproduced): every detach path under the test sandbox filters on the backing file (`image.startsWith(root + sep)`) but then detaches by DEVICE or mount taken from an earlier `hdiutil info` listing:
- `🧪️testing/🏖️sandbox/🖼️images/🟦️.ts`: `detachDiskImagesUnderV1` and `detachStrandedDiskImagesV1` call `detachDiskImageGuardedV1(target)` (target = mount, else the first `dev-entry`), `hdiutil detach <device>` then, if not busy by lsof, `hdiutil detach -force <device>`.
- `🧪️testing/🏖️sandbox/♻️reclaim/🦀️.rs` `detach_images`: same with `device = mount or first dev-entry`.
- `🏗️build/📸️checkout-snapshot/💽️volume/🧪️tests/🟦️.ts` finally: `diskutil eject <mount>` / `hdiutil detach -force <mount>` of the mount it created.
Time of check to time of use: a device number from a listing taken before the detach can name another image by the time `hdiutil detach /dev/diskN` runs (the CAS cache volume was re-attached by the cache role at that time, and my run left seven fixture images attached that a sweep was working through). A plain `detach` of a reused device, then `-force` when `lsof` finds no holder, takes the live CAS volume.

Fix (to apply after VIEW READY): `detachDiskImageGuardedV1(target, mount, run, expectedImage)` re-reads `hdiutil info -plist` immediately before each detach (and before the `-force`) and refuses unless the row whose device or mount equals `target` still has `image-path` equal to `expectedImage` (the backing file the caller selected); both callers pass `row.image`; the Rust `detach_images` does the same re-read. No force detach of a device that is not currently listed with the expected image.

Law test (`🧪️tests/🛟️guarded-detach/`): with a scripted runner whose second `hdiutil info` lists /dev/disk9 under another image-path, `detachDiskImageGuardedV1("/dev/disk9",...,"/tmp/x/fixed.dmg")` returns false and the calls contain no `detach`; with the same image-path it detaches; the sweep over a root never issues `detach` for a device whose listed image lies outside the root (property over random listings).

Cleanup done now: seven fixture images of my own runs (all under /private/tmp/grf2art, detached by their own mount point through `repo tools exec --light hdiutil -- detach <mount>`), then `/private/tmp/grf2art` removed. No other volume touched.

## Addendum (coordinator 22:1x): mount only, recorded attaches, same in the Rust twin

Rules to apply right after `FLIGHT 85 VIEW READY`:
1. `detachDiskImageGuardedV1(mount, expectedImage)` takes a MOUNT POINT only; a row with no mount point (device-only) is never detached by a sweep. Device numbers are not accepted anywhere in the signature, nor in `hdiutil detach` calls of the sweep.
2. Before each detach (and before `-force`): `realpath(mount)` must lie below the sandbox root, and a fresh `attachedDiskImagesV1()` must list that mount with `image === expectedImage` (backing file re-read); otherwise skip.
3. Own attaches: `🖼️images` keeps a registry `recordAttachedImageV1(image, mount)` written by the attach helpers of the fixtures (volume fixtures, private-repository) at attach time; the end-of-test cleanup detaches exactly the recorded pairs, by mount, under rule 2. Stranded images of a dead run: found by `strandedDiskImagesV1` (backing file under root, owner dead), detached by mount under rule 2.
4. Rust `detach_images` (`♻️reclaim/🦀️.rs`): rows without `mount-point` are skipped (today `device = mount or first dev-entry`), the detach argument is the mount, and `hdiutil info -plist` is re-read right before each detach to require the same `image-path`.

Law tests (in `🧪️tests/🛟️guarded-detach/` plus Rust unit tests in the reclaim module): (a) a scripted listing where the mount's image changed between the two reads: no detach call; (b) a mount outside the sandbox root, even with an image-path inside it: no detach call, for any listing; (c) a device-only row: no detach call; (d) recorded pair with an unchanged listing: exactly `hdiutil detach <mount>`; (e) property over random listings: every detach argument is a mount below the root whose re-read image equals the selected one. Rust twin tests mirror (a) to (d) through the `spawn_command` port.
