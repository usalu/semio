# Raster bootstrap preflight audit

Read-only source audit; no candidate, native build or browser was run.

## Missing required Raster plugin closure

The Raster entry in the canonical static site catalogue has no `requiredFiles`, unlike CAD and Forms. The staging flow calls `siteEvidenceErrors(candidate)`, but that function discovers only plugin folders already containing `🔣️.json` or `🧾️receipt.json`. It requires at least one such folder, then verifies only discovered folders. A candidate with some other plugin's valid records but no Raster module can therefore satisfy this evidence gate. A missing Raster bridge, descriptor or generated JavaScript is also not a condition checked by that function. This is a gate coverage defect; it is not evidence that the currently building candidate is missing those assets.

Before the expensive mounted smoke, compare the ordinary staged playground session's selected Raster module URL and every statically named bridge, generated JS and core against the candidate. Require each path to exist exactly or be represented by the pack manifest, and require the Raster module's own descriptor and release receipts. Do not merely require any plugin record. The existing mounted Brush smoke remains the runtime proof.

Evidence: `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json` (Raster versus CAD and Forms); `site/release/evidence.ts` (module discovery and per-discovered-module verification); `site/stage-raster-pages.ts` (calls evidence immediately before smoke).

## Cached part trust

The canonical loader checks part size and SHA-256 when fetching from the network, but both boot's cache hit and the route's cache hit return cached content without checking it. A corrupted or externally modified existing Cache Storage entry therefore bypasses this check and can break a warm reload even though the pack's manifest and network assets are correct. A cold browser profile does not encounter this case. A lightweight acceptance fixture can seed a cache entry under a valid content-addressed key with wrong bytes, then assert eviction and network recovery; this audit did not execute such a fixture. See `🚀️boot/🟦️.ts` download cache hit and `🛰️routes/🟦️.ts` part cache hit.

## Implemented closure gate

The evidence gate now requires the Raster deployment directory `🖨️raster`, release component receipt identifying `raster`, descriptor pair files, bridge, transpile receipt, generated JavaScript base `semio_hub_raster_component`, and at least one core covered by its existing receipt comparison. Required module identity is configurable for the stand-in tests; the staging call uses the Raster default without a staging-file edit. The generated source catalogue declares the Raster plugin and physical directory; the managed crate and wasm output establish the base.

The neutral cases cover missing module, bridge, descriptor JSON and binary, receipt, transpile receipt, generated JS and core. Fast-glob independently enumerates the fixture's files and checks the same closure result. Identity and base mismatches are also rejected. Before the fix the required-module regression failed (run 20261227T084712535Z-52557-ye40jn); after it the release suite passed 9 tests and 62 assertions (run 20261227T084850103Z-61050-a7ps7o). This is a static preflight, not a mounted candidate or browser proof.
