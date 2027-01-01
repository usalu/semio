# Pending World surface loader

Restored the missing World3dHost pending mesh source. It validates the original using the existing cancellable, ranged model-file path, reads in bounded chunks, and decodes with the shared meshopt-enabled GLTFLoader. Its returned scene owns an idempotent release that deduplicates geometry, materials, textures, image resources and skeletons across all decoded scenes. Cancellation before decode refuses immediately; cancellation during decode releases the late scene before refusing.

The independent Three oracle passed 20261231T192321022Z-92654-jbqspk (2 tests, 5 assertions): decoded geometry parity, initial cancellation, single release of shared textures/images, and cleanup of a scene returned after cancellation. A focused Vitest file covers the same behaviors; the repository-native run is queued. This path expects the existing upstream normalized GLB selection contract and does not add a new public file picker or progress UI.
