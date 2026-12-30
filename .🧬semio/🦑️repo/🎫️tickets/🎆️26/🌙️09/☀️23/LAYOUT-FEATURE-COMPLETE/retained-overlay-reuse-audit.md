# Retained preparation overlay reuse

## Result

The canonical retained distribution path cannot safely reuse a prior prepared overlay for source `8db198a1df0c` when the guest/session changes. It must create a fresh leased overlay and recopy the retained source cut. The existing API has no caller-provided overlay-root or “reuse overlay” mode.

## Evidence

`🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts` calls `withRetainedSourceCutPreparationOverlayV1(workspace, invocation, args, sourceCut, ...)`; inside the lease it calls `readPinnedPlaygroundSessionV1`, passes `SEMIO_PLUGIN_CATALOG` from that fresh session into `playgroundChildEnvironmentV1`, and invokes `build(overlay.root, ..., sessionInput)`. The build adds `sessionInput.request` to `artifactInputs` and maps that request to `sessionInput.digests` in `expectedArtifactDigests`. Thus the guest/session receipt is a required fresh artifact input, distinct from the source digest.

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts` implements `withRetainedSourceCutPreparationOverlayV1` as a call to `withRetainedPreparationOverlayV1`, which resolves the exact checkout snapshot by digest, captures the retained cut, creates `withOwnedPlaygroundSourceOverlayV1`, and deletes the overlay ownership in `finally`. `recheckRetainedPlaygroundPreparationOverlayV1` verifies the overlay inode and the checkout snapshot digest before and after the consumer. `requireRetainedPlaygroundPreparationOverlayV1` requires the exact live invocation/cut/control and `overlay.sourceDigest === cut.sourceDigest`; the child receiver hashes the overlay receipt and refuses when it differs from the cut digest.

These checks prove custody and exact source identity, but the overlay is an in-memory lease object whose lifetime ends with the callback. No stable overlay cache key includes the session receipt, and no API accepts a prior overlay to borrow. Reusing the old directory would either bypass the fresh `sessionInput.request` receipt validation or risk mixing source and guest artifacts. Therefore the safe optimization boundary is after this preparation step (reuse exact unit-cache artifacts by their existing fingerprints), not skipping canonical overlay preparation or manually copying/repackaging it.
