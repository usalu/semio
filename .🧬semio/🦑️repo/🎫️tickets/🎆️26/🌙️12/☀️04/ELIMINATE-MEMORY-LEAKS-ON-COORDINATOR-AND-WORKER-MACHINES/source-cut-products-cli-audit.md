# Source-cut products CLI safety review

The proposed targeted command is `repo cache gc --area=source-cut-products [--dry-run] [--language=en|de]`. It is not implemented: the existing collector does not establish the requested protection for all live cuts.

`liveSourceCutIdsV1` in `🏗️build/🧹️cache-gc/🪦️source-cut-products/🟦️.ts` enumerates only `checkoutSnapshotBaseV1(root, environment)` and captures that set before entering `withRepositoryCacheStoreMaintenanceV1`. `checkoutSnapshotShortBaseV1` admits an independently chosen `SEMIO_LAND_CACHE`; the products partition is selected separately by `machinePathV1` and `SEMIO_MACHINE_STATE_DIRECTORY`. Thus distinct snapshot bases may share a products store, and a live cut from another base is not accounted for. The pre-maintenance live-set observation also permits the set to change before deletion. The whole-products maintenance lease protects store access but is not a registry of every existing snapshot base.

A safe implementation needs a complete, authenticated registry or equivalent ownership proof for every snapshot base that can produce into the partition, plus a custody protocol that prevents a cut from becoming live during its products' deletion. Only then should a narrowly routed command call the existing collector. No production files were changed, no collector was run, and no active machine state was touched.
