# First worker registration and Draw startup

After verifying the initial offline files, Draw now gives worker registration and first activation a single ten-second startup budget. A native registration that has not returned no longer holds the editor forever. Manual Open online still starts immediately. Both paths release the temporary activation wait. The browser's native registration can still finish later.

Draw watches worker ownership as soon as it starts after either fallback, including before a pending native registration returns. The first claim takes ownership without reloading. A different controller later retires that startup and goes through the existing save check once. If registration returns after retirement, its update offer cannot overwrite the recovery state.

- The registration deadline cases failed in `20261230T033612824Z-25212-jayc4y`. Controller replacement before a delayed register result failed separately in `20261230T033742808Z-81964-jamva2`.
- Full startup and worker suites passed 147/147 in `20261230T033808961Z-99004-k5te3k`. The neutral fixtures cover manual and automatic fallback in registration and activation, listener cleanup, first claim, and a save-gated replacement before native registration resolves.
- The controlled package passed staging, digest-pinned promotion, installed-byte verification and the packaged worker probe in `20261230T033808952Z-99003-03gyfs`.
- The library now moves keyboard focus from Cancel to the progress control at a non-abortable file handoff and returns it to the initiating control unless the user moved elsewhere. The mounted library and adjacent suites passed 99/99. [Library handoff verification](draw-library-handoff-focus-dec30.md)
- The short-pen-stroke change now carries the last finite pen pressure sample to the end of a stroke below node spacing. Independent fixture and raster checks passed. Native Rust parsing and behavior remain unverified. [Brush pressure verification](brush-stationary-pressure-dec30.md)
- The broader two-tab save handover audit produced a deterministic failure where the original writer lost its lock after the requester had timed out. The production fix is in progress. [Handover regression](draw-handover-long-save-audit-dec30.md)

The native and frontend producers and Chromium run are still in host admission. The fixture package did not replace the Pages preview.

The native brush regression file contains both the stationary dab and short-stroke DrawingSession tests. Its exact test route dry run is also waiting for host admission (session 66052). At 03:39 UTC the fleet listed only g1-m12 free, but its readiness loop was absent. The native tests and fresh release remain separate verification requirements.
