# BIM Restart Plan at 00:04 UTC on December 14

A new coordinating session took over this ticket. It changes the approach from private staged candidates to working on the live tree.

## Findings

- The previous session's 712-path private candidate (`🗑️generated/bim-build-2315`) never reached the live tree. All 712 live files still match their base hash, and the candidate was never compiled. 152 older candidates were deleted, and the newest three are kept.
- This Mac (`g1-m15`) was retired by `g1-server` at 1797156045431 for stale-base writes. Its attestation now satisfies the coordinator's own undo gate in `CLEAR-WORKFLEET-BLOCKERS/sw-retire.ts`: publishCode 3 (at least 2 is required), 0 incoming, sync on, converged. The installed daemon (Dec 13 14:22) contains `StaleBasePolicy` and `PublishGateCase`.
- The local tree is stale against the newest group snapshot. For example, the boundary schema lacks `GitPolicy`, and `🛤️lanes` lacked the `sceneOverlayLaneWire` re-export. The BIM playground fails at boot on exactly those files. See `snapshot-drift.py` for the measurement.
- Memory: `fseventsd` has a footprint of about 41 GB and swap is nearly full. The capacity gate still admits about 6.8 GB. There is no passwordless sudo.
- `.claude/launch.json` `bim-react` now matches the working layout entry: `SEMIO_LANGUAGE=en`, stale-component policy `serve`, HMR off.

## Plan

1. Bring the local tree in line with the group, using guarded lift on probation or targeted resync of drifted sources.
2. Boot `bim-react` on port 6302 and drive House, Office and Demo through the Editor and Viewer surfaces.
3. Exercise the IFC, GLB, gbXML, SVG, BCF and PDF exports, checking them with independent oracles (IfcOpenShell, lxml, pypdf).
4. Run the native Rust and feature tests of the BIM model workspace and the hub and Stdio compositions.
5. Fix the defects found directly in the live tree.
