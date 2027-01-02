# BIM opening placement, Sheet clipping and view reopening checkpoint

The [106-path corrected review](🗑️generated/bim-release-review-r09-ifc-7d9cbf037cdf63f94fdb.json) has SHA-256 `7d9cbf037cdf63f94fdb3565643780afb44dfb88dcbdc7778854d11736973f1c`. Readback `20270101T103137252Z-4296-clui11` verified every staged object hash and matched added and changed paths against provisional 1739. The original approved r09 selection remains bound to its unchanged review.

## IFC wall openings

The [opening placement correction](bim-ifc-opening-body-patch-1027.md) composes occurrence, solid and profile frames for ordinary straight-wall rectangular voids, checks alignment and coverage, and reports unsupported straight-wall cuts in English and German. The [physical fixture](ifc-offset-void.ifc) exposed a 0.10 m error. The old product placement read put the void 0.35 m along the host wall, while the actual geometry puts it 0.45 m along the wall. IfcOpenShell schema and geometry oracle run `20270101T102459721Z-96505-vlv1nx` confirmed the fixture and physical void bounds. The source-stage tests parsed the complete Rust after-images.

A [sixth scoped browser proof](bim-ifc-opening-body-probe-1029.md) is required before shared acceptance. It checks the imported opening and host identities, dimensions, sill and exact offset in both languages. Unit tests reject the old offset, wrong host and missing void. The handoff and promotion gates reject missing or revoked opening evidence. Native execution and the candidate-mounted browser test remain pending.

## Sheet clipping and view reopening

Red run `20270101T102915283Z-1570-b22gnx` confirmed Sheet clipping copied the full input drawing after creating the replacement collections and recopied source geometry per clipped region and line fragment. The [staged patch generator](bim-stage-sheet-crop-allocation.ts) keeps retained geometry and metadata, copies only emitted paths and skips flattening entirely when conservative path bounds are outside the frame. It reuses the same straight and bulged bounds as the view crop. Focused run `20270101T103100907Z-3515-qo2hkw` passed four tests and 65 assertions, including independent three.js and SQLite cases for crossings and curved bounds. The impact on real browser timing remains unmeasured. The separate rich-preview prefix starvation for crops without a prepared viewport drawing still needs revision-bound prefiltering or resumable viewport work.

The mandatory [view reopening acceptance](bim-reopen-closed-view-audit.md) now requires the original tab and surface to detach before reopening. Tests reject a missing close control, retained tab and retained surface. Both browser capsule profiles passed capture and readback after deterministic Schedule composition.

The [hard-disabled pane custody review](🗑️generated/bim-pane-disabled-boundary-source-linked-read-custody-successor/review.json) has 268 paths and SHA-256 `72e95d3775dd9a23cc901b2e3d2d5fec2bf280a00ed50738be506c467b7bc5b9`. It stages exact linked-read ownership, cooperative close cancellation and release only after the continuation settles. The same readback run verified every pane preimage and staged output. The real action dispatch still needs original pane turn threading, full producer census and an authenticated native terminal before enabling custody. See [linked-read custody](bim-pane-linked-read-custody.md).

## Verification and release

Run `20270101T103211451Z-5205-nxczbw` passed 386 tests with 4,336 assertions across 85 files. The disposable Pages installation and recovery rehearsal `20270101T103211451Z-5207-pwb3cr` passed.

The approved r09 run `20270101T045909792Z-88579-e77rvy` is live at Cargo workspace 12 of 254, waiting for host memory. JCO `20270101T082219210Z-97944-yslj7k` and the isolated native geometry check `20270101T092317487Z-20990-ghna7v` remain live in admission. The corrected IFC watcher `20270101T103211438Z-5204-q7hfln` awaits successful r09 completion and pins launcher SHA-256 `b2a8cc57737f2edb30f5329af7c18178c75b893071ac871b00b6d2814831a247`.

No candidate receipt has issued. Production browser checks, hardware timing and installation in the clean [GitHub Pages checkout](/Users/ueli/Documents/bim.semio-tech.com) remain pending.
