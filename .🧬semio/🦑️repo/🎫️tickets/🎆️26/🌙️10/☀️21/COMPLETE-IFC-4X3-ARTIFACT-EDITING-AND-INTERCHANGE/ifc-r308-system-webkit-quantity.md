# R308 stock WebKit quantity probe

The ticket probe exercises the original IFC2X3 Architecture slab #44 and both reported quantities. It checks project units, the separation of accessible name and description, a populated raster, and exact area and volume bytes through two Undo and two Redo actions. Only its final export requests a native download. The existing macOS host compares that file with the browser's Blob and enforces a loopback origin and a single download. The probe drives the editor DOM programmatically.

The same probe completed on real Chromium and produced an actual download with exact hash `5482d3e5d5522af8a4409433b39d8141099b12f0fba243d2ed45b3f00d251628` in `20261230T035611804Z-80920-js49g5`. The real Chromium test substitutes only the WebKit result-message bridge. The macOS host compiled in `20261230T035619241Z-81233-oig3b7`, and its source and binary digests were recorded in `20261230T035631135Z-81753-ukensx`.

The exact R308 WebKit command `20261230T035631124Z-81752-x3reef` spent over 14 minutes waiting for its initial memory reservation. It was cancelled before launch after the Pages checkout advanced to R309. No new WebKit browser verdict was produced. The R309 Chromium and stock Firefox test results are recorded independently. [R309 release](ifc-r309-release.md)
