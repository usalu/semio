# Dispatcher Versions

Read-only peer and stable local captures were verified and saved to `/Users/ueli/Library/Application Support/semio/recovery/g1-m18-dispatch-versions-0d4bb5588aa5`. These are point-in-time versions on the same physical device, not convergence proof. No peer path was changed.

- `g1-m18`: `055f88fdab6a8af8f048611cb4a260bed9791b271b0d4a6b86a80a45e0dc121b` (39818 bytes)
- `g1-m01`: `ede25b0e27455bd2f5ad0ac09a7c11c2c7079b8fb6ca9308448015ac7fb559a8` (36530 bytes)
- `g1-m14`: `a13e3265afa0c94bc17be925ff413fae40eb799dd7c9f4fb1a7f6adb34ecefc7` (39576 bytes)
- `g1-m12`: `a13e3265afa0c94bc17be925ff413fae40eb799dd7c9f4fb1a7f6adb34ecefc7` (39576 bytes)



A fresh independent read verified all four captured backup records. In the immediately preceding sample, the local source remained stable while m12 and m14 matched the previously captured local source; m01 still had the pre-change source. The fixture matched local on m12 and m14 and was absent on m01. The local source then contained the additional signing-refusal test. These are point-in-time comparisons and do not establish whole-tree convergence. The earlier capture and line comparison are preserved in 📝️dispatch-peer-versions-initial.md.

A later read-only status sample found both g1-m18 and g1-m01 replica daemons alive and reporting no health failures. Their reported beat lag was approximately 6 seconds and 115 seconds respectively. That status does not establish whether the older m01 file will converge or whether other paths are synchronized; no peer service or file was modified.

A read-only attempt to inspect the g1-m01 fleet section returned no data because the scheduler load observation timed out. The gate status still showed its replica process alive; neither observation proves byte convergence.
