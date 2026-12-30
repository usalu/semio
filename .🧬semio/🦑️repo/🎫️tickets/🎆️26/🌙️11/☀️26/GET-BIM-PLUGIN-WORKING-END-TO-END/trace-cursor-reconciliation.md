# Trace cursor reconciliation

## Shared palette repair

Canvas2d and World3d trace consumers required the missing `resolveToolRunTracePalette`. The attempted authenticated peer requests waited in local promotion/capacity and were canceled before execution; three earlier peer snapshots did not contain the palette. Implemented the narrow current consumer contract using the existing root-aware `resolveColorHexes` over the authored verdict and highlight token expressions, without changing cursor or provisional behavior. The new neutral regression checks all resolved verdict and highlight paints against the styling resolver and the independent Three.js color parser. It failed before implementation in `20261228T142823193Z-8125-c725wm` on the missing function.

The requested light live BIM link `20261228T142855895Z-9182-257tg7` passed with 2,445 modules and no problems. The full requested surface-trace Vitest config `20261228T142855896Z-9183-7szy9y` passed all five files and 22 tests, including the cursor regression and new palette test.

The existing trace owner used a process-global window cursor map and accepted only the live window IDs; the current shell importer and trace test use a shell-root argument and `claimTraceCursor`. Authenticated g1-m21 receipt `20261228T140232431Z-48259-8wq8r5` supplied the matching owner (SHA-256 `cd660ff626af3c8db4d0289bf68be4759e4ad64ee0e2b3862df1d29121f4d096`); its test and shell importer were byte-identical to live. Reconciled the owner with its shell/document/window-scoped cursor claim, replacement-safe release, scoped view state and document-lifecycle-aware store reset. Retained the live provisional-ID context and hook absent from the donor.

The prior actual focused failure was `20261228T140146986Z-46473-cu3bfn` (`claimTraceCursor is not a function`). The requested focused Vitest rerun `20261228T140335607Z-50797-r381n5` remained queued behind the release for managed memory and was canceled before execution; the full trace suite was not run. No post-fix test pass is claimed.

The separate lightweight focused-suite rerun completed after the source reconciliation. All 21 cases across five suites passed (`20261228T140412791Z-52371-zj8mgr`), including the exact cursor echo case. The live BIM link passed all 2,441 modules (`20261228T140412791Z-52372-3qfqgk`).
