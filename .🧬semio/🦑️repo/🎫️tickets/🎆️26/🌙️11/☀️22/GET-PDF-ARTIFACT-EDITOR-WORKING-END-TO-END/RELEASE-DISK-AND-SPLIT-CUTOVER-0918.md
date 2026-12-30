# Release disk and split-plugin cutover review — 2026-12-27 09:18 UTC

## Admission and custody

At approximately 09:16 UTC the workspace filesystem reported 10,786,238,464 free bytes, below the previously established 14,495,514,624-byte hard floor by 3,709,276,160 bytes. Rel29's own log was still waiting outside submission. This is a sampled physical free-space value, not a lane-size accounting or a prediction of future availability.

Read-only lane metadata shows the warm PDF lane p17ed1, two marked plugin-describe owners in p2df02, and two marked note-component owners in p8fae1. The replica-converge lane p46878 had no live marker or holdUntilMs and reports 3,588,240,257 logical bytes. Neither marker absence nor logical size proves that the owner has relinquished custody, that its contents are safely recreatable, or that deleting it frees that many physical bytes. Its reported logical size is also below the sampled deficit. Do not remove it on this evidence. Earlier review already found the apparent pool/idle-collection readers can alter bookkeeping, so none was called. No deletion, allocation, offload, or build was initiated here.

The declared NFS Fleet store and its artifact return do not by themselves establish a local Cargo target or transferable exact native compiler receipt; see [Fleet receipt audit](FLEET-CARGO-RECEIPT-AUDIT.md) and [store route](REL28-FLEET-STORE-ROUTE.md). No newly verified offload path or actionable safe physical reclamation was demonstrated.

## Pages cutover with the split

Current [site builder](build-pdf-site.ts) lines 29–43 computes the stdio-pdf dependency closure and writes both catalog rows into the session. Lines 93–99 intentionally remove stdio's bridge and executable component while keeping its descriptor. The retained out3 tree exhibits that layout; the pdf descriptor declares the stdio dependency. Thus a test that merely checks descriptor presence cannot establish that the dependency's bridge can be imported. The source loader first checks a descriptor, so a later actual parent-plugin activation is a separate condition. This is a cutover watchpoint, not a demonstrated failure of the pinned PDF editor: the builder explicitly assumes the parent is descriptor-only, and this read-only audit did not establish a reachable activation of it in the current app.

Before installing a new split-graph candidate, validate its sealed catalog and full dependency closure against the exact captured source, verify the pinned editor's real startup and document journeys against the finished static candidate, and specifically record requested stdio and stdio-pdf routes and failures. Any newly required executable parent must be shipped and tested rather than inferred from the presence of its descriptor. The builder permits a stale dormant stdio staged component (line 37), so this is not by itself proof that that retained descriptor belongs to the new source cut.

The existing [prepublication guard](PAGES-PREPUBLICATION-GUARD-0813.md) checks planned destination drift immediately before writes; it does not make the subsequent multi-file renames an externally atomic deployment. Publication must therefore expose a coherent completed checkout generation, and the final installed projection must be checked after installation. No site or checkout was altered in this audit.
