# Layout continuation at 21:55 CET

## Source changes

- Layout PNG and PDF exports share one paged raster admission path for PNG, JPEG, and GIF. This path uses the framework signature classifier and decoder demand. It posts the actual decoder receipt before returning a failed advance.
- The framework paged GIF decoder now hands back a page-owned raster. It batches pixel background initialization within existing page grants and accounts fixed owner metadata separately from work. The original slice-backed callers keep using the normal contiguous raster. Layout samples either owner directly and feeds the same immutable byte source into PDF color and alpha output.
- Added a reusable byte-fragment interface to the neutral read contract. Paged sources and checked ranges can lend a contiguous fragment without copying; PDF replay keeps the fragment as it advances across pages. The contiguous PDF fast path remains.
- Package scan charges for copying, all three digest/CRC passes, and finalization. ZIP replay charges by extent for each source and output step. One 256-byte scan hash step quotes 49 work units. The cancellation fixture explicitly denies 48 units before granting 64 for the same staged input.
- The Native ProgramBridge crossing retains the exact plugin/instance identity with the outcome. The existing Shell Abandon route now stages the broker receipt under that binding, and Shell has a persistent one-step closing-session owner for subsequent integration. The role-switch caller, completion routing through terminal quiescence, and physical teardown gate still need integration.
- The storage agent implemented callback-scoped native parent journal proof and existing-image read facades. The live repo loader promoted a sealed generation. Managed test routing now reaches generators, where the image-backed dependency store remains missing. The proposed alternate volume has an isolated placement decision and fixtures, but production placement and per-volume admission/reclamation remain unfinished.

## Verification

- 18 focused Node tests passed in run 20261213T205148153Z-24195-t4qh03. These cover export oracles, Browser retirement receipts and host identity.
- The isolated Rust probe compiled the real PDF RGB/alpha projection and the real byte-source interface. It checks segmented reads with and without direct fragments, checked range clipping across a page boundary, identity against a contiguous source, and undergrant preservation. Run 20261213T205424269Z-25389-z2gtza passed. The probe substitutes a small output ledger and an in-memory segmented source. It does not exercise the mounted guest, the real framework allocation ledger, or the real GIF decoder.
- Rustfmt parsed the edited Layout files. Scoped diff whitespace passed in run 20261213T205416386Z-25331-xwoziz.
- The portable GIF fixture, independently decoded with macOS sips, now underlies a Layout retained export fixture comparing both PNG and PDF to its PNG reference under a 64-unit work loan. The active GIF library and Layout Rust tests could not reach compilation, because the registered assets-build generator cannot resolve jsdom. Direct registered Cargo check also hit stale-binary-contract during an in-progress repo reinstall. The storage doctor reported 24.28 GB free versus 29.18 GB required for the missing dependency image after the Cargo gate reclaimed idle cache lanes. The live repo reinstall process was confirmed, and its log shows that it is waiting for a 180-second quiet source window before capturing peer changes.
- The next WebP work generalizes live VP8L prelude primitives to immutable paged byte sources. The owned prelude, full raster decode, and mounted commitments remain open.

## Local custody

A new exact 28-path local archive was validated at SHA-256 `ba46cc95e345c608c2ea5f56f1078138234fff668b383696c546150db50fa18e`. Earlier snapshots include the retained Package mount and cancellation changes. The worker remains under the coordinator's stale-write guard. No forced publication or replica restart was attempted.
