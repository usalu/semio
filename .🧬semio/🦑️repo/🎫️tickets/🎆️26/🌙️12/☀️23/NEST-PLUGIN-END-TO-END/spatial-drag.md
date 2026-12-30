# Spatial drag

The World3d selection asks for cumulative live dispatch. A per-window gesture stores the grabbed live rows in its context and publishes one replacement MovePlacements leaf per tick. The resident nesting run holds those rows while solving around them. Release commits the final leaf once, applying pinning and snapping at the drop; abort retracts it. Rotation shares the streamed path because World3d applies live dispatch to every enabled gumball handle.

The host fixture checks the dispatch flags; the gesture regression exercises stream, resume, commit and abort against the existing spatial drag fixture. The coordinator is running the native 3D check.

The World3d host opts into an identity stream at grab, through `gumballHoldOnGrab`. Subsequent ticks revalidate the frozen identities against the current document and abort if none remain.

The independent `spatial-grab-oracle.ts` replays three grab cases and six existing cumulative cases against the real host state machine with mocked UI adapters and Three.js; all nine passed. The repo test-file operation selected zero tests. Native 3D checking was queued by the coordinator and had not been admitted when this note was written.
