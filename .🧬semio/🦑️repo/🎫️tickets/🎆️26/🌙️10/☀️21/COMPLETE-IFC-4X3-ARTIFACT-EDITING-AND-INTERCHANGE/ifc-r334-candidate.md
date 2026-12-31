# R334 verified Pages release

R334 combines the IFC2X3 authored composite source binding, IFC4 column extrusion-depth editing, and malformed edition-worker response rejection. Ten assets total 6,847,779 bytes. Build manifest SHA-256 `4c99762b258297ee75bdec03c686a7a713efdaf4d2f148d56d6925768da110fb`.

- Two fresh builds matched byte for byte (`20261230T090010017Z-40568-9aawue`, `20261230T090010048Z-40569-8agz6s`). Authentication `20261230T090016818Z-40799-m3133q`. Seven composed sources passed strict type checking in `20261230T090010033Z-40570-ilagtc`.
- Guarded application `20261230T090135506Z-43539-47g0wu`. Ordinary build and independent exact manifest verification `20261230T090150104Z-43998-fwqsgd`, `20261230T090204350Z-44439-88785j`.
- Exact Chromium focused run passed 5 cases with 27 assertions `20261230T090037319Z-41503-hc28co`. Installed source IFC4 tests passed 8 cases with 1,312 assertions `20261230T090204350Z-44440-bmwqwc`.
- Stock Firefox 162.0.1 exact smoke `20261230T090519244Z-50964-i57n1a` authenticated all ten assets and verified the fresh profile. With the authentic Psets IFC4 file, German `4,5` changed the observed canvas and an actual native download changed only solid #509 depth from `3.` to `4.5`. Undo returned original SHA-256 `0fc7870a8c2a9a7883836b3e7445c1a11fe0d8c9f12dccce617754c7341d7e78` and Redo returned edited SHA-256 `2d5dae136248b0cd79e07c90bc714fb880ffbbdcd37a7f2419a0b3adb220f3c7`. [Exact browser proof](ifc-firefox-ifc4-depth.mjs)
- True server loss and R332→R334 handoff `20261230T090804403Z-57049-a323gw` restored the original native material draft on both pinned releases. R334 then opened the authentic Psets IFC4 file offline, updated its actual raster, saved the depth draft, reloaded offline, restored the changed bytes, and replayed byte-exact Undo/Redo with the same edited raster. [Handoff proof](ifc-real-release-draft-handoff.ts)
- Actual system WebKit `20261230T090955877Z-59834-nk9rn6` verified the authentic IFC4 German `4,5` depth edit, a changed raster, native downloads and exact Undo/Redo byte equality. The host exited and its process was absent afterward. [System WebKit evidence](ifc-r334-webkit-depth-evidence.md)
- Full managed regression `20261230T090212886Z-44720-h0nvpm` and independent aggregate `20261230T092217465Z-76886-up3e99` verified 625 cases and 24,389 assertions across 354 files. All 14 slices passed without retries. Suite fingerprint `a0c6f48c1177e287f3882d892b947d7ca2487021f46b615c0898afe843a5c594`.
- Staged in the local GitHub Pages checkout by `20261230T092221966Z-76967-6nigrz`. Independent checkout authentication `20261230T092234718Z-77277-98s5qh` verified all ten bytesets. The checkout itself passed 5 cases with 27 assertions `20261230T092234716Z-77279-l13xqu`, including exact native IFC4 depth/history/draft, earlier IFC2X3 composite material and worker request refusal.

The user retains commit and push.

[IFC4 depth scope and evidence](ifc4-depth-candidate.md) · [IFC2X3 composite scope and evidence](ifc2x3-composite-material-report.md) · [Worker response evidence](ifc-edition-envelope-guard.md)
