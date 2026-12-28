# 🔶️ ASIF for the `dependencies` partition: map of the paths and size comparisons (27 December 2026)

Read before any edit. `N` = `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage`, `B` = repo library `⚡️caching/💾️storage/🔒️enforcement/📦️budget`.

## Path of the partition
| Step | Code |
| --- | --- |
| capacity | `B/🟦️.ts` `repositoryPartitionEnvelopeV1` → `B/📐️elastic` `pinnedCapacityV1` (cuts to free host bytes) |
| admission | `requireRepositoryPartitionFitsHostV1` → `requireImageFitsHostV1` (need + 64 MiB); `N/🧹️cleanup/🎛️command` action `create` (capacity + 64 MiB) |
| open | `B/📥️opening` → `N/🌐️platform` → `N/🔌️backends/🍎️mounted-image` → `N/🍎️image` `openNativeImageStorageV1` → `openPersistentNativeImageV1` |
| birth | `N/🧹️cleanup/🎛️command` `create`: `hdiutil create` UDRW + `hdiutil resize` |
| mount, reopen | same owner: `acceptOwner`, `inspectPersistentReceiver`, `verifyPersistentFacts` |
| retire, reset | `N/🍎️image` `retireNativeImageStorage*` + `N/🧱️fixed` expectation, `N/🧹️whole` |
| publication, funding | `N/📤️publication`, `N/💰️funding`, `B/📥️opening/🏪️store` |
| relocation, boot heal | `N/🌐️platform/🥾️boot` |
| grow | `growNativeImageV1` has no caller; `📁️directory/📈️grow` is the directory backend. Neither runs for `dependencies`. |
| import | `📦️import` imports funded children (unit lanes), not the partition itself. |

## Size comparisons and what they protect
All compare the *file length* of `fixed.dmg` with a number taken at another time.

| Where | Compared with | Protects |
| --- | --- | --- |
| command `stamp`/`stampFrom`/`exact` (all `check()` calls, `verifyPersistentFacts`, existing bindings) | identity captured at creation/open | same file, not truncated or replaced during custody |
| command `acceptOwner` existing, `inspectPersistentReceiver` | `image.json` `size` | the receipt belongs to this backing |
| command identity strings `[dev,ino,size,root.dev]` | cleanup/maintenance requests | exact backing of a loan |
| command recovered child, protected parent | `observation.size`, `request.backing.size` | same backing as observed |
| command `create` | `<= maximumPhysicalBytes` | accepted envelope |
| `image` retire (2 functions) | receipt `size`, and before/after detach | original image retired |
| `fixed` expectation, receivers, retirement | receipt/facts/request `size` | same; its existing `asif` branch compares *physical blocks* across a detach |
| `whole` | receipt `size` via `nativeImageBackingMatchesReceiptV1`; same `asif` blocks branch | terminal retirement of the original |
| `publication` owner/platform/observation/initial | request or snapshot `size` | exact backing of a publication |
| `funding` backing, boot heal, `store` | receipt `size` / snapshot | same |

## Decision
One rule instead of per-site exceptions: **the size of a backing is its declared extent**: the file length of a raw file, the header capacity (sector count × sector bytes) of an ASIF container. A stat helper answers that size; every backing stat goes through it, so every comparison above stays and stays exact. Raw files are unchanged. `size` in a receipt is the declared extent; an ASIF receipt also carries `container: "asif"` (see below).

No identity is weakened: dev, inode, single link, receipt hash, ancestry and mount directory stay; `size` becomes header format + exact nominal capacity (stricter than "never smaller"). What a raw size check also caught and ASIF cannot: truncation or extension of the container file itself (content, not identity; a same-size in-place overwrite passes for raw today too).

So the map does not forbid the change. Work goes on.

## Built (stage `~/.local/share/semio/asif-dependencies-stage`)

- Storage modules import `nativeImageBackingStatSyncV1` as their `lstatSync`, so every comparison above reads the declared extent and none was edited or dropped. Only a file named `fixed.dmg` of 1 MiB or more is read as a container.
- One comparison changed in kind: the retirement expectation of an ASIF backing pinned its *physical blocks* across a detach. Measured on macOS 27.3.1 with a 256 MiB image: an idle attach and detach moves them (25,354,240 to 25,366,528 bytes), so no ASIF image could be retired. It now pins the nominal capacity, as for raw (dev, inode, magic, receipt hash, mtime and ctime stay).
- Measured with the same image: `hdiutil attach` refuses ASIF (the product already attaches with `diskutil image attach`), `hdiutil info` lists it, file 9.7 MB at birth and 26.5 MB after 16 MiB written, capacity constant.
- Policy: `partitions.dependencies.asifBirth` = first run 6,144 MB, floor max(2 GiB, 1 %). With the initial extent the birth asks 8,256 MiB on a small volume (about 10.4 GiB at 1 TB).

## After the review (27 December)

- **Rollback.** Without a marker the previous code refuses the image for good (its receipt is valid, the size differs): confirmed with the live modules. With `container: "asif"` its closed schema refuses the receipt, so its torn-receiver path drops the unowned image at the next ordinary open, which is also how its reset opens: confirmed with the live validator and torn module on a fake receiver. Not while the image is still attached (reboot or `hdiutil detach` first). The rebirth then needs the old 27,890 MiB again. The key is not `format`: six dormant branches (observation, funding, whole, publication) switch on `format: "asif"` and compare physical blocks, which move.
- **Host floor.** A born sparse image is not opened (`create` mode) below max(2 GiB, 1 %): `image-host-below-floor`, English and German. `existing` mode (collectors, reset) is not asked. Refusals of other partitions name what sparse images may still take; admission itself is unchanged.
- **Truncated container.** Measured on a 256 MiB image holding a 16 MiB file (26.6 MB long): cut by 2 or 8 MiB, `diskutil image info` reports the same numbers, the image attaches and mounts, and the file is **gone, silently**. Cut by 20 MiB, info and attach fail; that is `attach-refused`, thrown once, never retried. No header field states the used extent; only the chunk tables do, an undocumented format not parsed here. A raw image catches this by its size. **Open.** An unattachable image also blocks its own reset (reset opens first), as for a damaged raw image.
- **Rust.** `🩺️doctor/🔎️probes/💾️storage/🧷️rebind` reads the declared extent in source; **not compiled**. The mounted receipt reader (`store/🍎️mounted`) also compares file length, but opens graph, diagnostics and products only, never `dependencies`.

## Container length (27 December, after the truncation finding)

Measured on macOS 27.3.1, 256 MiB image:

| State | Length |
| --- | --- |
| detached, untouched | unchanged |
| attach and detach, nothing written | +12 KiB (first run); 20,971,520 to 11,534,336 bytes (after an earlier deletion) |
| attached, 24 MiB deleted | 44,380,160 to 20,971,520 bytes, no command of ours |
| `hdiutil compact` | refused: "image format not supported" |

- So "smaller while open is damaged" is **false**: the mount's trim shortens the file, during the attach and later. Paths that shorten it: any attach, any deletion inside, the kick, reclaim. No path can write the new length itself, macOS does it.
- **Nearest strict rule (not built):** record the length after each detach of ours and demand it at the next open; mark the record open before any attach and then demand nothing. It catches a change to a container we closed. It misses every reboot or manual eject (no record of ours), which is the normal end of a worker's long-attached `dependencies` image, and any crash. A truncation then stays silent. Length cannot make ASIF as strict as raw.
- **Built:** the reset removes a sparse image whose attach is refused, without attaching (`unattachableSparseImageV1`, `retireNativeImageStorageV1`); a cut of 2 or 8 MiB still attaches and resets the ordinary way. Tests cut 2, 8 and 20 MiB and retire; **not run**. The reset's own catch is covered only by its decision test.
- **Decision for the main session:** do not land, or accept that `dependencies` content is checked by its consumers only (not examined), or keep raw and lower the birth need by growth (`growNativeImageV1`, not connected).

## Open

- **Full host.** A writer that already runs outside a stage is stopped only by `ENOSPC` (stages stop at the disk floor, heavy commands wait at the warden's hard watermark, the floor check above stops new opens). Openers that skip `openRepositoryCachePartitionV1` (publication through `openNativePlatformStorageV1`) are not asked. Raw images grow sparsely too, but their nominal size fitted the free space at birth; an ASIF one need not. Not closed here.
- **Stale fault on a worker.** `readyImageNeedMegabytesV1` (`🚦️ready/🟦️.ts`) raises a stage's disk need to the "needs N MiB" of its last failure. A worker whose record still says 27,890 is held by that until the record is cleared. Owner: `worker-readiness`.
- **Not verified on ASIF:** in-place kick and compaction (`🍎️image/♻️reclaim`, `👟️kick`), the other workers' macOS versions.

## Status, 27 December 2026: parked, not offered for landing

- Reason: a container cut short can mount with files silently missing. A raw image refuses that by its length. For ASIF the length proves nothing after a crash or a reboot, because macOS shortens the file itself (measured on 27.3.1: 44 to 21 million bytes by a deletion inside, then to 11.5 million by an attach and detach without writes).
- No test and no type check of `~/.local/share/semio/asif-dependencies-stage` has run.
- Untried ideas, in this order:
  1. A quick file system check (`fsck_apfs -n` on the attached, not yet mounted device) after every attach that did not follow a clean detach by us. To measure: does it notice a cut of 2 and 8 MB, and how long does it take on a full image?
  2. Do the readers of `dependencies` verify content anyway? Then a missing file is found and the image can be reset.
  3. Stay raw and be born smaller, then grow (`growNativeImageV1`, no caller today).

## An honest demand for the raw image (open, after the typecheck switch, the overlays and the runtime pilot)

- Demanded today: 27.9 GiB free at birth (`needBytes.darwin` 29,177,675,776 plus 64 MiB). The demand is real for the size the image is born with: `hdiutil resize` refuses a size above the free space.
- Content on the hub: 14,918,463,488 bytes (`.cache/b/d/usage/usage.json`, 27 December 05:46). The hub keeps it in a plain folder at the moment, not in a mounted image (seen: same device as the checkout).
- Largest image file known: 20.3 GB on g1-m08 (23 December), an upper bound for its content.
- An image keeps the size it was born with, so a smaller birth needs either a margin that is never exceeded or growth (`growNativeImageV1`, no caller). To decide with the content of all workers; asked worker-readiness.

## Who needs the image at all (27 December, about 06:05)

- Two storage kinds are declared (`🔌️backends/🧬️schema`): `mounted-image` (macOS only, enforced by the volume) and `directory-partition` (all platforms, a counted limit). A machine keeps the kind it has; without either, macOS prefers the image (`preferred: kernel-quota`). Read in the code.
- The hub has the folder kind (`fixed.dir`). worker-readiness sees no image but a filled `.cache/b/d` on m02, m03, m07, m10, m11, m15, m16 and m20: probably the folder kind too (inferred).
- Images: m08, m17, m18, m22, and m21 (mounted). Space their files take, upper bounds: 9.6 (m18), 15.9 (m22), 18.3 (m08), 21.8 GiB (m17).
- So the 27.9 GiB concern only a machine that starts from scratch or resets this partition. Open: m06.
- Simplest way out for such a machine, without new code: the folder kind. Its limit is counted, not enforced by a volume, so making it the default for lack of space is a decision for the main session.
