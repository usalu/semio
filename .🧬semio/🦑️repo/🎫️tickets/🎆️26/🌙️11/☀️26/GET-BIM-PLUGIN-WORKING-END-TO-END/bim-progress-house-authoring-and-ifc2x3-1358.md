# BIM source progress at 13:58 UTC, December 13

The earlier Cargo child `20261213T133146845Z-53127-h76brm` remained live and reported 1,560 seconds waiting for the full 2,898 MiB admission. The active command already uses one Cargo job. An independent recovery audit found no source-matched lower estimate. Fleet availability was only partly observable because key readers timed out or returned 401. No verified worker or funded replacement was established. [Admission recovery evidence](native-cargo-reservation-recovery-audit.md)

## IFC4 Family House

The staged fixture had a duplicate block for opening ordinal 10 after the completed ordinal 11 door. The second block tried to use the door as the predecessor for the earlier window. The writer explicitly requires the predecessor ordinal plus one. The duplicate also shadowed the original receipt before retirement. The test detected that regression on the previous fixture.

The repair keeps the first cellar window and the entry door in order and uses the entry door as the predecessor for Hall Window, Kitchen East Window and Kitchen North Window at ordinals 12–14. The existing paid receive and retirement calls are reused. The independent IfcOpenShell oracle checked both byte-pinned IFC4 captures and the pinned authored snapshot. It verified hosts, the New phase, window type values, exact three-marker property sets, and relationships for rows 5271–5279. The postimage passed the duplicate and continuation assertions in `20261213T135731882Z-59484-4my5yo`. Rust execution remains pending.

Fixture stage `house-paid-ground-next-windows-after-connector-1356-delta` has manifest `72a71d6b46042b1925e6473aacfb082a299b402311d36f8174576cd28f20cf2d`. The next authoring transition crosses the ordinal 15 kitchen void to a Living Room Window with only one derived marker.

## IFC2X3 Basement Bay

The connector line and segment and the first inner arc endpoint were composed alongside the IFC4 fixture changes. IFC2X3 source proofs require the original adjacent edges and use the exact writer and point cache frontier; no live source was edited. The inner circle, trimmed inner arc, closed profile and wall output remain. [IFC2X3 source frontier](ifc2x3-spatial-frontier.md)

## Reproducible cut

- Canonical `bim-canonical-1358.json` SHA `93b5f7671a0474a56136867ea6e9437df9eed275f7d0a6f0989fbf85d30929b2`, 343 ordered deltas, 574 composed files. Native source verification passed with 3 new parses and 1,164 reused receipts for the final increment.
- Locked `bim-build-1358` SHA inventory `73f728cf62ee1a83bb7da6edce97d3c3af69e39af948f6f52cf297d7676b2398`, four preserved predecessor artifacts. Guarded linkage passed in `20261213T135845499Z-59972-ieg5dm`, checking 576 inputs and both native Cargo entry points. The active compile still targets the earlier candidate.
- The second Mac census at 13:58 showed `fseventsd` at 3,362,624 KiB RSS and one CPU core, with the working replica at 283,056 KiB RSS and 1.36 CPU cores. The OS reported 41% free memory. This is a point sample and the cause of the filesystem service's memory growth remains open. No daemon or system service was stopped.
