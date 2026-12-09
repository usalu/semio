# WGPU Held Cut Verifier

The held cut `158568dbe6c4` contains the older runtime verifier, which requires all registry manifest ancestry; the live verifier uses the producer’s shared ancestry selection. The retained preparation overlay is materialized from the held cut. `withOwnedPlaygroundOverlayChildV1` executes the overlay’s `📜️script.ts`, so the managed retry executes the old verifier even after the live fix. Rebuilding the same cut cannot repair that verifier; a fresh cut containing the fix is required. Further independent witness failures remain untested.

Correction: `📸️prepared/🟦️.ts` invokes renderer preparation in the parent before launching the overlay child. The earlier conclusion that the cut child necessarily executes this renderer verification is unsupported; the retained receipt’s owner identifies the live path.
