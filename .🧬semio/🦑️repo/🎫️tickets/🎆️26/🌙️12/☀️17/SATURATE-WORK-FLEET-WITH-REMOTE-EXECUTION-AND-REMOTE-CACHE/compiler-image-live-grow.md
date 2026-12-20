# Compiler image live growth (2026-12-19, g1-server)

## Verdict
**Growing an attached fixed APFS-in-UDIF image is impossible on this macOS (27.3, build 26C62), root or not.** Nothing was changed in the code or on `.cache/b/r`; the six lanes and the two engine checks were not touched.

## Experiments (scratch images born like the repo's legacy birth: `hdiutil create -size 256m -format UDRW -fs "Case-sensitive APFS" -volname semio -srcfolder <seed>`, same `CRawDiskImage`/UDRW class as `.cache/b/r/fixed.dmg`)
1. Attached (mounted) scratch image, `hdiutil resize -size 1g <image>`: `hdiutil: resize: failed. Resource temporarily unavailable (35)` (EAGAIN, the backing is held by the attach). Same with `-imageonly`.
2. `diskutil image resize --size 1g <image>`: same EAGAIN; its help states "The image should not be attached before the operation."
3. Extending the backing file under the attached device (`truncate -s +256M`): the device keeps its size (`diskutil info`: 268.4 MB before and after). The kernel reads the size at attach only, so there is no block device to give `diskutil apfs resizeContainer` more room. No root question arises: the step before it already fails as the unprivileged user.
4. Side finding: this macOS rejects `-fs APFSX` for `hdiutil create` ("Invalid argument"); the accepted spelling is `Case-sensitive APFS` (the repo's ASIF birth formats with `diskutil eraseDisk APFSX` instead).
Scratch images were detached and removed.

## State at 08:50 CET
`df`: `.cache/b/r/m` 32 GiB, 7.0 to 7.3 GiB free (six live lanes of 5.2 to 8.5 GiB declared); host `/System/Volumes/Data` 87 GiB free. `repo cargo --store=shared --configuration=prototype -- check -p semio_os_store_link_schema` is refused with exit 75 ("only 7.3 GiB free (critical below 8.0 GiB)"), log `🗑️generated/live-grow/lane-try1.txt`.

## What the alternative needs (not implemented, and why)
The repo already has the second-volume design, but it is switched off and only half present in the `repo cargo` launcher:
- **Policy**: `📦️budget/🔣️policy.json` had `partitions.rust.imageShards` (`enabled: true`, root `u/l`, need 8 GiB) until commit `95907161be5` (Dec 17 04:24), which removed it. Without it every lane is born in the home image. `ensureLaneImageV1` (TS, `🧩️image/🟦️.ts`) births one case-sensitive image per new lane; `📍️placement/🔣️.json` already says "every new lane is born in its own image, never in the home image".
- **Launcher (Rust)**: `repo cargo` is the sealed Mach-O (`~/.local/share/semio/repo/g/<digest>/repo`). Its lane acquisition (`acquire_pooled_lane_prepared` with `ensure_lane_image` in `🖼️image-shards/🌱️lane-growth/🦀️.rs`) only mounts again and grows an existing lane image; it never births one (the TS side does). The ledger pieces for a birth exist in Rust (`select`, `capacity`, `born_event`, `append_event`, `lifecycle_command`, `shard_layout`), the execution does not.
- **Gate**: `host_guard` in `🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs` (`require_host_above_critical`) measures the free bytes of the home mount (`lanes::volume_bytes(store)`), so even with lane images a new lane is refused while the home image is below 8 GiB. It must measure the host volume that would hold the lane image (host free less host floor) when shards are enabled.
- **Existing lanes** stay in the home image until idle (relocation by `relocateIdleHomeLanesV1`), which matches "new lanes start while old ones drain".

Required change set (all schema first, vectors plus Python oracle): re-enable `imageShards` for `rust` (root `u/l`, `hostFreeReservePercent`), Rust birth of a lane image in `ensure_lane_image` (ledger `born`, `hdiutil create` + resize + attach through `lifecycle_command`), gate by lane-image host room, then rebuild and seal the `repo` binary.

## Why it was not done in this pass
- The rebuild of the Rust launcher and its tests needs a cargo lane, and a lane needs the 8 GiB this image does not have: the change cannot be compiled or verified here. Shipping an unverified edit of the sealed launcher into the shared, replicated tree would risk every machine.
- The only safe free-space sources are the dead temp directories under `u/l/d/b/tmp` (836 `engine-*` entries, 0.9 to 1.8 GiB, owners not yet classified) and the registry cache in `cargo/home` (1.5 GiB, shared by running lanes); I did not delete them because a long-running engine check may own entries.

## Recommendation
1. Once any one lane ends (free above 8 GiB), run the Rust change above through `repo cargo` and promote (`SEMIO_REPO_SEAL=promote ... repo doctor --only=tools --language=en`).
2. Until then, the image can only grow offline: when all holders are gone, `growNativeImageV1` detaches, resizes (`hdiutil resize -size <N>m`, sparse, no bytes written; host has 87 GiB free, so the policy 96 GiB declaration is cut by `hostFitCapacityV1`) and re-attaches.
