# Storage Without Disk Images: Design

**Trigger:** three hard wedges (2026-12-13 15:55 and 16:41, 2026-12-14 10:03). Userland stalled behind `diskimagesiod` while the kernel kept running. See [root cause](worker-wedge-root-cause-2026-12-15.md).
**Rule:** no userspace-served block device on any hot path.

## Decision

Use plain directories everywhere, with no disk images.
- **Caches:** the `.cache/b/<id>/m` partitions keep their paths and become plain directories on the worktree's volume, served by the existing `directory-partition` backend (already the Linux and Windows backend). An in-process meter (`maximumPhysicalBytes`) plus a host free-space floor replaces the image quota.
- **Snapshot lanes:** they move to `~/.l/<4hex>` on the checkout's own device, the existing fallback of `checkoutShortParentV1`. They are captured with `COPYFILE_FICLONE` (macOS `clonefile`, Linux `FICLONE`, Windows ReFS block clone). Each capture becomes a clone instead of a physical copy of about 2 GB.

Rejected alternatives:
- **APFS quota volumes** need a root step and boot mounts. `clonefile` cannot cross volumes, so the mirror copy would remain.
- **A hybrid** keeps all of that machinery for one property, the kernel quota.

The trade-off is that disk-full now hits the host rather than the cache. It is mitigated by admission against the meter and the floor, a single warden floor number, and `ENOSPC` relief (reclaim, then retry). APFS full is a graceful `ENOSPC`, not a stall.

## Inventory

Paths are relative to `🧰️framework/🔨️modules/🏃️process/`. `R` stands for `🧰️framework/🛍️products/🦑️repo/🔨️modules/`.

| Component | Role today |
|---|---|
| `📦️artifacts/🏗️native-build/💾️storage/🍎️image/*` (156 files) | Create, attach, grow, probe, detach and reclaim the fixed images |
| `…/💾️storage/🔌️backends/🍎️mounted-image`, `🪪️backing`, `🧹️cleanup/🎛️command`, `📤️publication/🎛️owner/🌅️initial`, `📤️publication/📚️witness/🍎️events`, `🌐️platform/🥾️boot/🩹️recovery` | Mounted-image backend and boot healing |
| `…/💾️storage/🔌️backends/📁️directory-partition`, `📁️directory`, `🧱️fixed` | The kernel-native backend that stays |
| `🏗️build/🤫️hot-volume` | fseventsd marker and image provisioning |
| `🏗️build/📸️checkout-snapshot/{💽️volume,🏠️short-base}` | The `~/.lv` overlay image and the mirrored ports |
| `R📚️library/🏗️build/📸️snapshot/🪨️lane-store`, `🚉️land/🏠️overlay-base` | Lane pool and mount checks |
| `R🤝️shared-worktree/🖼️fixed-images`, `💿️image-detach` and the twins in `fixed-images/🛡️detach` and `mesh/🛡️detach` | Opener and detach |
| `💾️state` and `🏠️machine-state` (`requireMachineImageMountedBelowV1`, opener) | Mount enforcement |
| `🧪️testing/🏖️sandbox/{🖼️images,🧹️image-sweep}` | Test image sweep |
| `🏗️build/🌡️host-capacity/{📡️sampling images counter,💿️disk-probe}` and the `native-image-attach` lease | Probes |
| `R📚️library/🏗️build/{🧹️cache-gc/🧟️orphan-images,🧺️fleet-collect/🧹️leaked-images,🩺️doctor/🔎️probes/💿️disk-arbitration}`, `🌐️remote-execution/🛰️sidecar/🗄️cache/🧷️products-image` | Image hygiene |
| `R📚️library/🏃️process/🦀️cargo/🛤️native/🖼️image-shards`, `…/🗑️unit-hashes/👟️kick`, `…/🚰️gc-once/🖼️images`, `R📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget` | Elastic sizing |
| `R📚️library/🏗️build/🗄️cas/🧊️volume` | CAS sparsebundle on the store server |

## Steps

Each step leaves the repo working, and each comes with language-agnostic fixtures plus TS and Rust twins.

1. **Fold-safe on darwin.** Allow the `caseFold:"insensitive"` mode for the `exchange` port on darwin (`📁️directory/🧬️schema`, `📁️directory/🟦️.ts`). Add a fold-collision guard to publication. Fixtures: case and NFC/NFD collision sets. Scan the seven live partitions for collisions; any hit escalates that partition to an APFS quota volume.
2. **Single backend.** Remove `mounted-image` from `🔌️backends/🧬️schema/🔣️.json` and its capabilities, add `clone` and `fold-safe`, and route darwin to `directory-partition`. Selection fixtures on all three OSes choose `directory-partition`.
3. **Lanes onto `.l`.** Drop `💽️volume` from `short-base`, drop `volumeOf`, delete `landMirroredPortsV1`, remove the lane-store mount checks and `silenceSnapshotVolumeV1`. Add a clone-capability probe that refuses an accounted copy over budget. Fixtures: path length, zero bytes written on clone, cancellation.
4. **Delete `💽️volume` and `🤫️hot-volume`**, plus the opener and `requireMachineImageMountedBelowV1` in machine-state.
5. **Delete the image stack** (inventory rows 1–2 and 7–13, plus `🧰️tools`, `📖️texts` and suite entries). Add a repository law: a deny-list fixture for `hdiutil`, `diskutil image`, `diskimagesiod`, `.dmg`, `.asif` and `sparseimage` outside tickets.
6. **The CAS store becomes a directory** with a meter budget.
7. **Budget schema.** Add `hostFloor = max(16 GiB, 10 % of the volume)`, `budget.*` and `laneBudget`. Delete `elastic.*`. Sampling feeds statfs free bytes into the floor.

## One-Time Switchover

This is a manual fleet pass, not migration code. The caches are derived, so they are discarded.
1. Deliver the new tree. Nothing in it attaches images.
2. Stop the agents and reboot without detaching anything.
3. Run `rm` on `.cache/b/*/fixed.dmg`, `image.json`, `~/.lv.asif`, `~/.lv.sparseimage` and `~/.lv.lock` while they are unattached, then `rmdir` the empty mount directories.
4. Remove the store images on the store server.
5. Restart the agents. The caches refill from the remote cache or a rebuild.
6. Check that `mount | grep -c diskimages` is 0 and that `diskimagesiod` is not running.

## Risks

- Fold collisions (scan in step 1).
- fseventsd growth per capture; the target is under 1 MiB per capture.
- `mds` load.
- Soft-budget overshoot by unmetered writers, absorbed by the floor and the warden.
- Rebuild cost after the wipe; stagger the restarts.
