# Mounted Viewer 1,024-Node Paged Witness — December 13

A new ticket-only source `viewer-limit-paged-native-dec13.rs` is prepared for the `pc` reconciled mounted assembly. It uses the actual `WindowResourcePage::text_range` and `WindowResourceReader` to select UTF-8 bounded resource pages and verify each segment's digest before parsing both lanes. The mounted job and snapshot are closed before semantic assertions. It targets 1,024 same-asset images with bounded turns. The bounded native run below passed.

To make space under hard host disk pressure, the parent authorized removing only these two exact, agent-created, reproducible witness executables after verifying hash and link count:

- `🗑️generated/ca/mounted-test`, 132,781,120 bytes, SHA-256 `bc62813a8e7399f98260d29085f04972339a5182d4b80aa3c1d109fac851341f`; source, scripts and report `candidate-assets-raster-peer-reconcile-dec12.md` remain. Its two asset tests also exist in the later `pc` assembly and passed the `20261212T232537486Z-72535-4tcrm9` matrix.
- `🗑️generated/viewer-shared-raster-scale/mounted-test`, 132,304,672 bytes, SHA-256 `2f160793aabc369813dae3edf7fca313ebf88538cc122df55a3cf7eed306c170`; source, scripts and report `viewer-shared-raster-scale-dec12.md` remain. Its scale test is also present in the later `pc` assembly and the reconciled run covered counts through 256.

Both executables were removed in `20261212T234556753Z-93408-f283oa` after checking their hashes, link counts and the later `pc` executable test list. No other binaries or shared store files were removed.

## Result

`run-viewer-1024-paged-native-dec13.py` reuses the guarded `pc` mounted root, test source, response, and scene/paint dependencies, adding only this focused test and the cached window-resource crate. The first managed compile `20261212T234635686Z-94036-e98dio` stopped because the supplied rlib had a metadata stub; the corrected run supplied its separate matching rmeta and rlib. Under 2,048 MB reservation `20261212T234650526Z-94342-hotj4x` linked and passed one test. Binary SHA-256 `d79cff2322721ed2c876cdf5737ac60b072d0110b7a64e55a4ffddc95c8c7707`.

The 1,024 referenced images completed in 70,533 bounded turns. The retained layers lane held 192,961 bytes across two exact window-resource pages, and the single PNG raster-source lane held 137 bytes in one page. `WindowResourcePage::text_range` supplied UTF-8 boundaries and `WindowResourceReader` accepted the ordered content and segment digest. The test read 1,024 `shared` asset references, one source URI, and bounds `[5, 7, 10, 10]`. It completed and retired the mounted worker and original snapshot source before JSON assertions. This corrects the earlier scale harness failure caused by requesting an entire oversized segment.

This is the actual reconciled mounted owner with the cached p43afb hybrid dependency graph and a direct diagnostic page-reader handoff. It does not exercise the R2 surface adapter, actor page requests/clears, the browser-hosted guest, general Unicode fixture content, cancellation or a fresh source-coherent runtime. The separate 1,025 case remains the earlier controlled admission refusal, not an orderly 1,025 lifecycle test.
