# Warden Image Reclaim (2026-12-12)

## Cause
- The in-image path existed (`decideDiskImagesV1` -> `repo cache gc --reclaim=<target - free> --area=unit-cache,cargo-store`), but:
  1. A host reclaim due (soft or hard) always won the tick over an image reclaim (`if start ... else if image`). A hard whole-machine host reclaim frees no HOST bytes when the files go away inside a sparse image (blocks return only by compaction), so it ended `futile` (131 of 159 runs) and the image reclaim only ran in its cooldown gaps.
  2. A futile narrow in-image reclaim (areas `unit-cache`, `cargo-store`) waited the full level cooldown (soft: 5 min) and then repeated the same narrow areas. The rust partition also holds `compile-cache-rust`, `nx-tmp`, `rust-tmp`, `cargo-home`, `nx-artifacts`, which the narrow list never touched.
- Observed today (dry runs and the run log of `repo cache gc --reclaim=8GiB`): with compilers running, the cargo collector holds 599-748 incremental sessions and both lanes, so it removes 0 B in either area mode; the 9.5 GiB seen after the manual run is not visible in that run's own output (image already had 9.7 GiB free when it started, i.e. space came back when compilers ended or from the warden's last hard run). The collector's custody rules are intentionally unchanged: no deletion authority is inferred from quota statistics.

## Fix (TS only; the Rust side only renders status)
- `diskImageReclaimV1(image,marks,policy,widen)`: deficit to soft + hysteresis (never below `usefulBytes`); `widen` uses the new `images.widenAreas` (rust: all seven rust-partition ledger areas).
- `decideDiskImagesV1`: a futile narrow reclaim escalates at once (cooldown bypassed) to `widen`, only when the wide list is larger; a futile wide one cools down.
- `diskImageFirstV1`: a host reclaim that freed zero host bytes (`futile`) falls through to the in-image gc; a hard image outranks a soft host.
- `decideDiskWatermarkV1`: a hard host escalation no longer cancels a running in-image reclaim after a futile host run (stops the soft/hard thrash the new ordering exposed in the oscillation corpus).
- Controller: records `widened` in the image history and applies `diskImageFirstV1`.

## Files
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/{🟦️.ts,🔣️.json,🧬️schema/🔣️.json,🎛️controller/🟦️.ts}`
- Tests: `.../🧪️tests/🎯️image-areas/🪜️escalation.test.ts` (new), `.../🎯️image-areas/🟦️.test.ts` (widenAreas ledger law), corpus `.../🧪️tests/🟦️.ts` unchanged and green.

## Rollout
The warden runs in the native repo binary; a `repo run repo-mcp:install` is needed for it to take effect (not run: a cargo grant was active).
