# Dispatcher Versions

Read-only peer and stable local captures were verified and saved to `/Users/ueli/Library/Application Support/semio/recovery/g1-m18-dispatch-versions-81226af1be65`. These are point-in-time versions on the same physical device, not convergence proof. No peer path was changed.

- `g1-m18`: `a13e3265afa0c94bc17be925ff413fae40eb799dd7c9f4fb1a7f6adb34ecefc7` (39576 bytes)
- `g1-m01`: `ede25b0e27455bd2f5ad0ac09a7c11c2c7079b8fb6ca9308448015ac7fb559a8` (36530 bytes)
- `g1-m14`: `0569e18ff398c52b4f4bbfe88825cd2f3648843c13219e559960a914667323c0` (38770 bytes)
- `g1-m12`: `a13e3265afa0c94bc17be925ff413fae40eb799dd7c9f4fb1a7f6adb34ecefc7` (39576 bytes)



A separate read independently verified all four captured backup records. A line comparison found m01 had the pre-change installer and no new test, m14 had the initial test before its interruption and short-path additions, and m12 exactly matched the local captured source. The observed differences were the edits from this ticket; no other divergent edits were identified in these captures. A separate read of the JSON fixture found it missing on m01 and byte-identical to local on m14 and m12. These were point-in-time comparisons only, not a whole-tree convergence result.
