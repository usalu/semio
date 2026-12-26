# Cancelled import stays at "Cancelling" (read on l2n; the patch compiles, metadata only, 90 crates; not reproduced, no test run)

**Cause.** A buffer's last retirement step asks `release_bytes` = its whole backing (`♻️retirement/📋️collection`). A mounted worker closes under `MountedOwnerPolicyV1::INTERACTIVE_COMPONENT`, which lends **1 MiB** of release, and `drive_typed_operation_worker` does not widen it. A larger buffer is never funded, so the close never ends and the operations behind it wait. 700×700×4 = 1.96 MB hangs; 500×500×4 = 1.0 MB does not. This also applies to a finished import's own close.

**Also slow:** before that step a byte buffer drained 64 KiB a step, billed as copy.

**`whole-release-on-l2n.patch`:** the policy lends 512 MiB of release a turn; vectors of bytes or of plain blocks ≥ 256 B are freed in one step; the paged law now expects one step for byte buffers.

**Open**
- The browser's self-issued host grant lends 64 MiB of release (`🎭️actor/🎟️retained-turn/🟦️.ts:98`, figure from geometry; the Kernel-granted actor path is unchecked). The guest takes the smaller figure, so one buffer over 64 MiB still sticks in the browser: a decoded RGBA image above 16.7 MP before downscaling.
- The app law (cancel at 10 %, 50 %, 99 % of decoding, during hashing and publication; then a stroke) is **not written**: it needs the raster app test harness, which could not be built here.
- Other retirement laws that count steps of byte buffers may need new figures.

**Downscale (`image-downscale-on-import-…patch`, its own figure is 11,796,480 pixels, not 4,194,304)**
- Source and scaled output coexist only while `ResizeJob` runs, which it needs; the source is dropped at the swap, without a release receipt.
- Held longer than needed: the JPEG job keeps coefficients and sample planes (about 7.5 bytes a pixel at 4:2:0) until the import's close. It should be retired right after `take_result`.
