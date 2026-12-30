# Portable catalog picker custody

Block’s portable ZIP can now travel through the browser picker into both Puzzle editors as an original catalog manifest and a separate map of mesh ordinals to host-staged byte URLs.

The browser reads stored ZIP32 members and validates the local headers, central directory, CRC, member order and GLB framing. It accepts both the browser writer’s contiguous stored records and the native writer’s streaming data descriptors. The host keeps the original manifest text and holds only the byte trees it generated from the picked ZIP. Puzzle3D and Puzzle5D validate the marker, member ordinals and references independently before preparing a catalog edit. Keeping the original manifest preserves signed zero and other authored numeric values across the handoff.

The browser associates the temporary holders with the exact attached local document and releases them after the durable reference index covers each tree. An explicit refusal discards the held files. A cancelled pick before dispatch releases unsubmitted holders. An uncertain terminal retains custody until the saved document settles the reference question.

## Evidence

- The stored ZIP, retained export, picker preparation and temporary custody suites passed 18 cases and 68 assertions in run `20261229T113354383Z-97040-c442yp`. ZIP checks used fflate and an independent Python ZIP data-descriptor fixture. Byte-store tests included exact reload of a separately staged 40 MB file and owner-bound retirement of a catalog’s multiple trees.
- The focused shell tests passed in `20261229T113839404Z-12846-k8sirw`. The catalog test carried an unchanged 72 KB UTF-8 manifest over three dispatch chunks, read the exact 1,440,388 staged GLB bytes through the real byte store during dispatch, and verified cleanup after explicit refusal by a mocked browser actor.
- The full renderer document-load suite passed all 35 cases in `20261229T113902335Z-13933-m9w02b`. This includes the ordinary signed picker, corrected WebP pending previews, and delayed stepped-import feedback. [WebP evidence](📝️webp-preview.md) and [feedback evidence](STEPPED-IMPORT-FEEDBACK.md).
- The guest verifiers passed against the actual 3D and 5D catalog binding code. Repository-wide Rust tests awaited capacity. [Puzzle3D evidence](PUZZLE3D-RANGED-INGRESS-BOUNDARY.md) and [Puzzle5D evidence](📝️puzzle5d-stored-ingress.md).
- The mounted acceptance fixture still independently reads the 120,000 vertices in the original GLB using Three.js. The staged catalog scenario now requires both Puzzle consumers to place the part, save the full byte tree in IndexedDB and reopen the same placement and mesh after reload. Only fixture generation ran in `20261229T113316415Z-95239-l3xrc5`.

## Release state

The Pages checkout still has receipt `44f51827c0fa402ede5baa99e4e4b5fbbfe20c8a4ff7be0e6afd4b970f2e3b1d`. The new Block build request `20261229T113413519Z-97938-rlvs42` is staged to a ticket-local candidate. The Puzzle3D and Puzzle5D browser-build sequence started under request `20261229T113528239Z-2596-qpr4bf`. Both awaited managed capacity at the checkpoint. Promotion still requires matching build receipts and the mounted acceptance tests.

Native browsing and export can use staged bytes, but a native catalog picker needs custody for the entire byte tree. The existing native guest staging folder has no per-pick holder. Its folder persistence and shared upload secure image trees. Native catalog import still requires securing byte trees before publishing their references and releasing them on refusal. Shared browser documents also require their storage owner to acknowledge the byte trees.
