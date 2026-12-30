# R159 private property label release

The Pages checkout at `/Users/ueli/Documents/ifc.semio-tech.com` received R159 at 20:16 UTC on 28 December. Its eight payloads total 6,423,952 bytes. The exact manifest SHA-256 is `e881f1f532da3881e8e13a104e18153158ed56f99bc817a8ba1ff48db2a807f8`.

In IFC4 and IFC2X3, the selected occurrence can edit a private, already present `IfcPropertySingleValue` with nominal type `IfcLabel`. Check editing verifies the exact product, relationship, set and property at the current revision. The Worker repeats the ownership check at commit. Inspection stays available for shared properties, unsupported value types and models outside the mutation record limit. Supporting proofs cover a 131,072-record ceiling, bounded probe lengths, duplicate identifiers and edition-specific text limits. The Worker validates size and Unicode before STEP encoding.

## Executed gates

- Actual Chromium edited `Reference A` to `Täg 42` in English IFC4 and German IFC2X3. In IFC4, Apply closed the panel. Reopening confirmed each exact value after Apply, Undo and Redo. A 511-character IFC4 label produced the validation message with Undo disabled.
- A second browser tab loaded the saved IFC4 draft through IndexedDB. Its Name and label commands replayed in order. Undo restored the old Name and preserved the label. The IFC2X3 shared fixture remained read-only after checking eligibility and exported unchanged.
- The independent WebIFC and full-byte comparator accepted 55 IFC4 records and 25 IFC2X3 records. Export SHA-256 values were `f79e8b1ebf6ebdec1947cdd61b4e7c7ccaac686bb574db786162aad8f686a357` and `ef99fc7371e4c21fbf93ee2cb1836bb32b923b47d395348dab9652bd5cd0dab9`. The shared export matched `d82052527cb23bc92326b1fd2e7eaa739a3aa8bca62cdcf7f4407eb01da12c7f`. Export verification `20261228T201120116Z-68164-uj8syk`.
- Exact packaged Worker tests covered independent WebIFC, supplementary Unicode boundaries and canceled Worker recovery. See [the independent audit](ifc-r159-private-label-independent-audit.md) and [the bounded ownership proof](ifc-earlier-private-label-bounded-report.md).
- The guarded source installation pinned ten paths (`20261228T201611433Z-8191-kjr4c6`). Strict ordinary TypeScript passed (`20261228T201620551Z-8881-jrxdru`). The ordinary build matched the independently authenticated candidate (`20261228T201633417Z-10132-6n3mbo`). The 14-file packaged regression suite passed 107 tests and 481 assertions (`20261228T201606134Z-7620-dpghtt`).
- Guarded Pages promotion `20261228T201637635Z-10676-41rcc6` and independent installed-byte verification `20261228T201644937Z-11603-kgb5du` confirmed the pinned manifest and all eight payloads.

The reusable [stock Chromium regression](ifc-earlier-private-label-browser.test.ts) was queued with a 950 MB reservation. The scheduler did not admit it, and the supplemental invocation was cancelled so the managed component run could proceed (`20261228T201950429Z-20481-wnsqz8`). The actual Chromium results above came from the authenticated loopback candidate.

The worktree is prepared for the user's commit and push. Managed component acceptance and authentic multi-user editing remain separate open release gates.
