# Projected source snapshot preflight — 2026-12-27 06:03 UTC

`captureCheckoutSnapshotV1` is the authoritative live-tree capture. Its request supports an explicit `entries`/closure, `expectedDigest`, read-only mode, and `afterCopy`; `afterCopy` is only an observation/test seam after each copied file, not a mutation or overlay hook. Exact capture seals a managed immutable checkout and refuses unless the observed digest equals `expectedDigest`.

`withProjectedCheckoutSnapshotV1` is not a general repair overlay. It accepts only an already sealed `sourceDigest`, verifies its receipt and immutable rows, then projects only the generated-output selection out of that checkout and seals the resulting digest. It cannot add or replace DWG files, and it does not issue custody itself.

The official continuity route is therefore: produce a fresh, explicitly repaired workspace/source cut through the first-party source-cut producer; capture that resulting tree with `captureCheckoutSnapshotV1` and `expectedDigest`; pass the sealed snapshot through `holdRunSourceV1`/`SEMIO_RUN_SOURCE` (or `SEMIO_OWNED_SOURCE_SNAPSHOT`) so every compiler stage reads that one immutable root. Existing Cargo/cache leases may be reused by content, but the new snapshot still requires a new digest/receipt and full verification.

The XLSX `assemble-guarded-source-cut.py` is a ticket-local guarded archive assembler. It verifies manifest and per-file preimages, staged hashes, duplicate paths, and path length before emitting `source.tar`/`source.json`; it is not a general checkout-snapshot API and cannot itself be treated as managed custody. It can supply the explicit source-cut payload only if the official producer/materializer consumes it and then performs the sealed capture.

Conclusion: no supported API exists to mutate/project repaired DWG sources directly into pinned C44. Use a fresh first-party source-cut/materialization route, then exact managed capture; do not mutate the retained C44 directory, fake a receipt, or use `afterCopy` as an overlay.
