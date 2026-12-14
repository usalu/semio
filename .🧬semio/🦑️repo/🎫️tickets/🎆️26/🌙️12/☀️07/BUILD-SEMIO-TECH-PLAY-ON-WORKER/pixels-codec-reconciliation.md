# Pixels Codec Reconciliation

Play's wasm build exposed mismatched paged PNG and raster interfaces. The shared CRC helper is now visible to its immediate parent for the sibling paged encoder. The paged raster lease quotes its actual sample lookup depth through `next_get_depth_demand(index / 4)`, matching its byte lookup. A focused test checks all channels of 300 RGBA samples against that underlying quote and checks the out-of-range boundary. A collaborating agent separately reconciled the filtered index, reservation failure mapping and paged retirement ownership.

The live-source wasm release check for `semio-framework-pixels-codecs` passed in run `20261212T163045243Z-90423-oqmi0k`. The native paged-raster lookup/depth unit test passed in run `20261212T163125570Z-91106-ac9ek5`. Repository-managed compiler concurrency grew beyond the requested one token, within its admitted memory budget.
