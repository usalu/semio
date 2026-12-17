# Image Usage Import

The shard module imports `nativeImageVolumeUsedBytesSyncV1` from an absent `⚖️availability/📏️usage/🟦️.ts`, but the exact exported function exists at `⚖️availability/🟦️.ts:58`. The shard's sole call uses it for volume `usedBytes`, falling back to statfs usage, while independently reporting capacity, backing allocation and host free space.

The existing implementation validates the mounted volume and APFS type and bounds diskutil's used bytes to capacity on macOS; elsewhere it validates statfs used bytes. It returns undefined on invalid input or failed inspection. The same module contains the async equivalent. This read-only audit did not execute a storage probe or change product source.
