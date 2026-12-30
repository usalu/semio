# Draw raster fragment reuse

The mounted raster publication now opts into splitting its ordered JSON at boundaries between image rows. The streaming scanner carries JSON nesting, quoting and escape state through bounded turns. It retains the full UTF-8 bytes and full-lane digest. Individual pages keep their content digest and may be reused at new ordinals by the receiver.

A row cut is optional. Admission reserves the existing fixed-layout capacity. The splitter cuts only when the worst-case remaining fixed pages plus pages already emitted fit the lower bound on the number of pages a legacy lane needed. This preserves the renderer's capacity for inline overlays. Single-image and small lanes retain the existing fixed path. The full digest and ordered complete image map remain authoritative.

## Verification

- The [bounded owner contract](owned-lane-row-contract.md) covers the actual 4 MiB limit, unchanged later image rows, UTF-8, full and fragment digests, exact coverage, and budget fallback. The authored native tests and borrowed raster text test are queued under `20261230T084737579Z-68417-ay19nb`. The changed Rust files parsed in `20261230T084802500Z-7577-3bbloy`.
- Independent JSON5 and byte-content checks passed two cases in `20261230T084617928Z-52202-a8hggl`. A changed earlier row reuses later fragments when admissible, while a short lane retains its original layout. Independent SQLite checks passed four assertions in `20261230T084628504Z-67915-mr6w3a`.
- The actual interpreter's resource reader passed the focused shifted-ordinal test in `20261230T084813587Z-25701-vh8wl8`, with 12 assertions. It reused two unchanged digests under different ordinal-based owners, requested only the new fragments, rejected an integrity mismatch, and reconstructed exact raster JSON.
- Both production compiler receipts and pinned Pages staging, browser, and promotion watchers remain live. Local build admission is still under memory pressure and the sole free fleet host has stale setup readiness. A new Pages candidate is still pending.
