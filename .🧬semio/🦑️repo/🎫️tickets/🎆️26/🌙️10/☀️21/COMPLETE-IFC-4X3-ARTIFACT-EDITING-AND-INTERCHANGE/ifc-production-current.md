# IFC editor readiness

## Runnable build

The local GitHub Pages checkout holds R334. The runnable proof of concept met the December 27 deadline. The ten exact release assets match `4c99762b258297ee75bdec03c686a7a713efdaf4d2f148d56d6925768da110fb`. The user controls commit and push. [R334 release](ifc-r334-candidate.md)

## Confirmed workflows

R334 was staged after 625 cases and 24,389 assertions across 354 files passed without retries. The checkout independently verified native IFC4 depth and exact export, history and draft, IFC2X3 composite material, and malformed worker request recovery. Stock Firefox and system WebKit independently verified the authentic German depth edit and exact download. The R335 ordinary source is authenticated, its focused Chromium and Firefox results are green, and its 357-file managed sweep is pending. [R334 release](ifc-r334-candidate.md) [R335 candidate](ifc-r335-combined.md)

The managed native source landing stopped on inherited IFC workspace lock discrepancies. The exact focused native runtime test is waiting for managed memory admission in the retained stage. [Native landing evidence](native-land-gates.md)

R330 passed 597 cases and 22,933 assertions across 341 files. The R331 source build adds exact edited-revision body previews, navigation deadlines and keyboard focus restoration. Its focused Chromium, stock Firefox and system WebKit checks passed. R331 was staged after 601 cases and 22,996 assertions across 344 files passed without retries. [R330 evidence](ifc-r330-release.md) [R331 release](ifc-r331-candidate.md)

R329 passed 588 cases and 22,206 assertions across 335 files after one unchanged slice retry. Chromium verified recovery against the staged checkout. System WebKit recovered an evicted entry and restored an edited draft offline with exact native Undo. [R329 evidence](ifc-r329-release.md)

R318 passed all 486 cases and 19,671 assertions in one complete sweep. The actual checkout verified original Structural geometry after an unedited draft restore, cancellation and exact native bytes. Chromium also verified the original basin’s localized boundary explanations and retained unsupported-geometry warning. Stock Firefox separately verified the exact restored Structural raster and IFC. The actual checkout also completed IFC4 worker edit, history, native download and local draft save through a five-second outage. [R318 evidence](ifc-r318-release.md)

The exact R320 package passed 497 cases and 19,784 assertions across 298 files and was staged before R321. It exposes ordered IFC4 layers with their declared units, restores keyboard focus and the previous page when leaving material details, and explains the open profiles of two authentic IFC4.3 spaces. [R320 evidence](ifc-r320-release.md)

R321 passed 502 cases and 19,869 assertions across 300 files. It adds the edition-specific read-only IFC2X3 layer route and keyboard traversal across material pages. Exact Chromium and stock Firefox verified authored layer values, protected write ownership and original IFC exports. [R321 evidence](ifc-r321-release.md)

R322 adds I-profile dimensions from the original buildingSMART beam. Chromium and stock Firefox verified its authored dimensions, localized labels and exact download. The staged exact build passed 508 cases and 19,942 assertions across 302 files. [R322 evidence](ifc-r322-release.md)

R323 was staged after passing 521 cases and 20,080 assertions across 307 files. It adds IFC4 type material layer inspection and a localized explanation of the original advanced cube trim limitation. Chromium and stock Firefox verified both workflows with exact exports. [R323 evidence](ifc-r323-release.md)

R324 adds a verified offline shell for reopening committed local drafts during a connection interruption. Exact Chromium and stock Firefox verified unchanged native export through Undo while the local origin was unavailable. The staged R324 build passed 526 cases and 20,120 assertions across 312 files, with one exact slice retry and independent checkout confirmation. [Offline shell](ifc-offline-shell-report.md)

R325 adds the two authentic IFC4 and IFC2X3 curved ceiling previews. The complete exact suite passed 546 cases and 21,988 assertions across 318 files. The staged checkout verified both native meshes, offline draft restore, exact IFC export and Undo. [Ceiling preview](ifc-r325-release.md)

R327 is staged after 563 cases and 22,098 assertions across 326 files passed without retries. It includes the IFC4 material values and original IFC2X3 sharp beam from R326, and adds recovery from stalled navigation and damaged cached assets. Actual system WebKit reopened a saved draft offline with exact IFC bytes after explicitly reselecting English. [R326 evidence](ifc-r326-release.md) · [R327 evidence](ifc-r327-release.md)

R328 passed 587 cases and 22,198 assertions across 334 files after both unchanged retry slices passed. The checkout verified the original earlier-edition large spaces and one IFC4 occurrence material replacement. Actual macOS WebKit reopened the committed offline draft with exact IFC bytes and without selecting a language again. [R328 evidence](ifc-r328-release.md)

R329 is in its full regression sweep. It repairs an evicted cached entry when an exact origin response becomes available. [Entry recovery](ifc-offline-online-entry-repair-audit.md)

## Open acceptance gates

- The managed native IFC component and descriptor need a current matching browser package. The retained Rust compiler ended without a test verdict. A focused source-owned test target is being prepared. [Managed runbook](native-ifc-managed-release-runbook.md)
- Authenticated two-user editing, short reconnection and published checkpoint custody need a genuine mounted run. The checkpoint verifier and bounded UI actions are ready for that integration. [Multi-user acceptance](ifc-multi-user-acceptance-gap.md) · [Actor transport review](native-actor-checkpoint-transport-review.md)
- Actual macOS WebKit passed the exact R327 native IFC2X3 area and volume edit, history, unchanged rendering and native IFC download. The R328 WebKit offline journey retained the chosen language and succeeded without reselection. The mounted managed native component remains a separate check. [R327 evidence](ifc-r327-release.md) · [Native WebKit gate](native-mounted-webkit-owner-gate.md)
- AdvancedBrep work has verified actual source surfaces and a 3D cap. The original curved cube still needs complete source-consistent trim, shared-edge sampling and solid proof. [AdvancedBrep source](ifc-cubic-linear-surface.md) · [Dimension authority](ifc-cube-advanced-brep-dimension-authority.md)
- GitHub Pages deployment will be verified after the user's commit and push. The local checkout and exact package have already been checked. [Production gate ledger](ifc-production-gates.md)
