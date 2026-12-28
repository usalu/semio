# Paint asset cache recovery

The local Paint2d images module matched g1-m11 SHA-256 ab022c2306a413b75aa68bd6396949a72490bba5f65c04b34f99792ed0c7cc77. The host already imported retainPaint2dAssetCacheV1. Peers g1-m01 and g1-m14 supplied identical newer module SHA-256 0e4ccce00007a1234100630ce12f6c70bdb2050db0c255a125ff82dea1ffbf2d, with the shared cache lifetime and bounded scene cache. The older local version was replaced only after its digest was verified. The live host was not overwritten.

The local asset-transport test matched older g1-m11 SHA-256 5ef65470de1a3e7c0d83c2e1391f86c69b7d415e94570203e294452578f84570. Both newer peers agreed on the updated test SHA-256 6451b1184778ccdb689138d8dc626e7a05739c58cb805af5d3912b1939677c5d and language-neutral lifetime.json SHA-256 89b6e87f3744a211ca26abf02e422c330419262a71f44a80bb4cfe95c8362555. The test update and absent fixture were restored under digest checks.

Official React config long run 20261228T040341548Z-57695-crb3cu passed all 38 tests across the asset-transport and embedded-mount files. jsdom emitted nonfatal unimplemented media pause/load messages during WGPU disposal.
