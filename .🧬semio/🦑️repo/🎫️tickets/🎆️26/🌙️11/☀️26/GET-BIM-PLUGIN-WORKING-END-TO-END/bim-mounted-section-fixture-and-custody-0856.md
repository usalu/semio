# BIM mounted Section fixture and pane custody progress

## Section acceptance

The [fixture generator](bim-section-pagination-ifc.ts) authored 66 walls and four columns in a compact IFC4 model. The [generated IFC](🗑️generated/section-pagination/model.ifc) hashes to `3281a3de3f8f1142dd1785bbec244e051db728f546f34bd9f429a578f4cade94`. Its independent STEP/SQLite check follows actual entity references, verifies storey containment, reconstructs the solids and confirms all 70 authored rectangles cross the intended cut. That gives two outline pages at the current 64-row size if the real import, Section projection and Outline all preserve them.

The [native export oracle](bim-section-pagination-model.ts) expects the source-backed `ifc-{GlobalId}` keys, exact wall and column populations, one storey, and authored positions, dimensions and heights. It rejects missing targets, renamed keys, altered geometry or a different persisted cut. The [mounted scenario](bim-section-pagination-mounted.ts) uses the real file chooser, BIM open dialog and typed metre coordinates to create the Section. It reads the saved native view before trusting the listbox, then checks every visible target and ordinal forward and back and verifies selection retention. The scenario also checks the native model after returning to Plan. The [identity audit](bim-section-import-identity-oracle-0845.md) and [typed input audit](bim-section-typed-marker-readiness-0848.md) provide the exact source anchors.

The [candidate-bound runner](bim-section-pagination-proof.ts) requires existing sealed build and package receipts, exact source and compact candidate pins, and the managed retained browser runtime. It invokes the existing acceptance policy in scoped mode for the [English and German browser entry](bim-section-pagination-browser.ts). It publishes a distinct Section proof on success and does not change the existing full release suite or evidence. The missing-receipt probe `20270101T085454318Z-85157-koy7ba` refused before browser or package work. No mounted candidate browser session ran. Actual IFC import, projected identities, typed marker behavior and native selection therefore still need the candidate run.

## Pane release source

The [257-path disabled review](🗑️generated/bim-pane-disabled-boundary-source-early-successor/review.json) has SHA-256 `bbe4ba8dcbe6ca66e41ac9a080b0dce5151bd6bc4788ff2adae13afc1b72e668`. It composes [exact Worker provider transfer](bim-pane-patch-provider-transfer.md), [early pending-close fencing](bim-pane-early-close.md), the [opaque native refresh handoff](bim-refresh-completion-handoff.md) and [deadline-independent funded retirement](bim-refresh-completion-retirement.md), along with the prior disabled stages. All 257 preimages matched the active provisional 1739 overlay in run `20270101T085616726Z-86621-hd2f3f`. The mutable overlay does not supply release authority. This successor remains unselected, the feature gates remain false, and exact close-control plus native compiled and mounted validation remain pending.

The combined run `20270101T085602929Z-86405-lun2nv` passed **117 focused tests and 2,035 assertions** across 33 files. Source-bound, model and DOM-fixture results do not prove a mounted candidate.

## Live release

The r09 handoff and WFC bridge child `20270101T082620008Z-29730-wwtg9j` remained alive at workspace **7 of 254**, waiting for capacity. The JCO declaration generation and standalone source-parent fixture jobs also remained pending. The final candidate receipt was absent. The [GitHub Pages checkout](/Users/ueli/Documents/bim.semio-tech.com) received no writes in this turn. Its earlier full baseline verification is in the [release report](bim-pane-integration-and-release-0829.md).
