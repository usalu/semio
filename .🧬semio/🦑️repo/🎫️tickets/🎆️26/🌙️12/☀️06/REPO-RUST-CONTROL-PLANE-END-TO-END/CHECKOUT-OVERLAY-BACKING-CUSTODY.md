# Checkout Overlay Backing Custody

The active checkout-overlay volume at `$HOME/.lv` is mounted from `$HOME/.lv.sparseimage`. A separate `$HOME/.lv.asif` is the retired historical backing according to the current source, attachment list, and file-handle sample. Its status as a required rollback copy or an input to an older still-running route would need separate custody evidence. The audit made no mount or storage changes.

## Source and live attachment

The active policy is `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/💽️volume/🔣️.json`. It declares the short mount `.lv`, a single backing `.lv.sparseimage`, lock `.lv.lock`, APFS volume name `semio-overlays`, maximum 128 GiB, and marker `.semio-overlay-volume`. Its create command specifies `hdiutil create -format UDSP -fs APFS`. In the neighboring TypeScript owner, `landOverlayVolumePathsV1` selects that sole backing and `landEnsureOverlayVolumeV1` uses that path for create, attach, and detach. No authored current fallback, migration dependency, or alternate ASIF filename appears in this owner. Run `20261216T063102432Z-17524-rtpyt0`.

Tracked policy in commit `2dab52f85178` dated 2026-12-09 explicitly selected `.lv.asif`, with the same mount, lock, name, maximum and marker. The live policy changed the backing. Older sealed code that still selects the historical filename could act on it if invoked for new overlay acquisition. The marker alone cannot distinguish which backing produced a mounted volume. Runs `20261216T063116269Z-17765-947bi9` and `20261216T063132045Z-17961-vh9faj`.

At 06:30 UTC, the ASIF inode was 354854995 with 20,762,386,432 allocated bytes and no current write observed. The sparseimage inode was 451959439 with 21,424,701,440 allocated bytes and current writes. Both are on host device 16777234. The mount is on device 16777268. The independent DiskImages attachment list and mount observation joined `.lv` to `.lv.sparseimage`. The scoped open-file check found the disk-image helper holding only the sparseimage and no open ASIF descriptor. Runs `20261216T063052498Z-17334-w1mnxg` and `20261216T063035467Z-17067-dzatdj`.

The fresh staging cut and sealed source `4b5bf3683536` both name `.lv.sparseimage`. At 06:31:51 UTC the active sparseimage was still changing and the old ASIF still had its Dec 15 15:49:53 UTC timestamp and original allocation. Run `20261216T063148373Z-18195-8anb0c`. After verifying the detached predecessor independently, the root task reclaimed it under the user’s low-disk authorization and measured 20.74 GB recovered. The active sparseimage remained mounted.

## Warden path selection

The watermark’s overlay measurement, host-bound detection, and snapshot backing-pressure collector now share one resolver for image paths. For the overlay ID it selects the backing and mount directly from the checkout owner’s policy. CAS and any other fixed image row still resolve their existing paths. The embedded disk-watermark policy and schema bytes were preserved so this live source change does not cause the frozen frontend’s native admission contract check to decline.

The neutral fixture includes both files at the same time with distinct capacity and allocation, a stale configured overlay template, a case with only the retired backing, and an unmounted-overlay case with a measurable CAS image. Python independently resolves the checkout owner, computes measured rows, and matches the TypeScript result. The preserved policy path shape also passed the real retained recovery fixture exercised on disposable same-volume snapshot lanes. Runs `20261216T063716029Z-23461-s9z0z4` (10 floor tests and one recovery test, 96 assertions) and `20261216T063716022Z-23460-crfubg` (scoped diff check). No live Warden, image, mount, or cache was operated on during verification.

The live disk-watermark policy and schema are byte-for-byte identical to frozen `4b5bf3683536`. Run `20261216T064112636Z-28725-qq1wdk`.
