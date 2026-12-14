# Overlay Image Reclaim Audit — December 13

The observed overlay backing allocation was 13,949,530,112 bytes and the mounted APFS reported 5,348,745,216 bytes used; their difference is not a proven recoverable amount. Prior observed volume capacity was 128 GiB.

The native image subsystem has an authored online kick (`🍎️image/👟️kick/🟦️.ts` and its schema). On Darwin it checks the exact image mapping through the hdiutil plist, finds the mount's APFS container, creates or finds a `semio-trim` sibling, mounts and unmounts that sibling, and deletes it, while the primary image remains mounted. It samples host allocation, optionally writes a 256 MiB canary when the host has eight times that much free, and reports effectiveness. The sibling cleanup contains a force-unmount fallback; this is not authority to force or detach a live overlay. The schema records a measured 32 GiB effective-container limit; the observed 128 GiB overlay exceeds that, so success cannot be inferred.

The existing repository caller `kickRepositoryImageOnlineV1` is private to declared repository cache partition maintenance and acquires the exact partition's shared `native-fixed-image` resource lease, preventing an exclusive detach. The overlay image has a different owner and namespace: bounded inspection of checkout snapshot, land and overlay volume code found no overlay-specific kick entry, applicable cross-owner image lease, or safe command. Calling the generic port directly would not establish overlay owner authority. The separate offline `reclaimNativeImageV1` explicitly detaches and reattaches an idle image; it is not suitable for a live overlay. No supported action for this exact image is presently proven.

No data, images, mounts, or settings were modified.
