# BIM Progress, Capacity and Development Speed

December 13, 2026, 21:03 UTC

## Progress and fixes

- The private Family House IFC4 candidate now stages all 12 Spaces, three Zones, four Area Schemes and five Dimensions through row #5595. I corrected the upper Space completion checkpoint, added scope-checked Area Scheme and Dimension loans, and charged retained memory for Dimension cursor progress. IfcOpenShell agreed on the corresponding rows and relationships in two retained exports. The latest candidate packed 699 files and passed guarded build-route linkage in run `20261213T210249280Z-90108-z2867a`. Rust compilation and paid execution remain unverified. [Dimension vectors](house-remaining-dimension-authoring.vectors.json) · [Zone and Area vectors](house-zone-area-authoring.vectors.json)
- The private IFC2X3 candidate stages a paged wall host census, typed BREP and swept host receipts, and the first real Cellar Door attachment lookup and point. I corrected the paid host indexed read and rebased the opening lookup on that corrected source. The first BREP insertion fixture remains unexecuted. The complete wall census and opening insertion sequence still need to reach normal dispatch.
- The initial IFC4 wall GUID fixture captures the issued GUID of the actual first House wall. The complete key map, freeze transfer, and BCF selection remain open. The next IFC4 rows for four Tags, a Note, a Leader and occurrence property sets have independent reference vectors. The typed annotation source and ordered property source are staged, and their writer work remains open. [GUID custody](house-ifc4-guid-map-custody.md) · [Tail vectors](house-post-area-authoring.vectors.json)
- The coordinator's g1-m15 publishing fence is still in effect. The candidates preserve pinned base and preimage hashes. This pass changed no live product files, Git state or daemon state. The repository launcher is currently falling back to the sealed implementation after the live tree failed to provide a required authorizer export.

## Timing and resource use

The next milestone is a guarded native compiler result. I replaced the superseded queued build after checking that its owned Cargo process had zero grants. The old process exited 130 and released its wait entry. The replacement verified the 696-file 2050 package and reached the guarded Cargo queue with one compiler job. At the latest sample it was the only waiter, requesting 2,898 MiB against 307 MiB of effective admission headroom. There were zero heavy grants. The latest 699-file package has passed linkage. The active compiler request still covers the earlier 696-file package.

Three specialist agents are advancing IFC2X3 openings, IFC4 annotations, and the GUID map in parallel. The main lane handles composition, independent validation and build coordination. CPU remains available for light checks. The host has 16 GiB RAM and the latest sample recorded about 30.3 GiB of swap in use. The fleet execution probe returned Unauthorized, so the active build uses native capacity admission. I kept one heavy compiler request queued and left the reserve in place.

There is no reliable finish date. Compiler diagnostics and funded tests will determine the next fixes, and a fresh deployment must still prove cold Family House and six downloads, Office, Demo, same-run IFC GUID and BCF selection, installed and registered Stdio, WGPU House Plan/World/Storeys/reopen, and the complete IFC2X3 route.

## Memory incident and durable development improvements

The prior incident investigation found recursive producer-to-Cargo launch as a source of overlapping compiler work. The producer guard rejected the recursive launch under the old launcher and in a 13-assertion regression. The earlier macOS pause has no captured process ledger that assigns all system memory at the moment it occurred. The current headroom and swap readings show why admission must cover both managed process trees and unmanaged host demand. [Incident evidence](codex-fleet-memory-incident.md)

1. Run a focused compiler check immediately after syntax and preimage verification. Schedule it on the first ready worker that matches the exact source digest, target and toolchain. Retain the receipt so subsequent agents can start from a compiled candidate and diagnose only their changes.
2. Enforce one reservation across the full process tree, with cross-platform child ownership, recursion rejection, bounded escalation and cancellation. Feed actual peak memory back into estimates by task type and keep a protected interactive reserve. Show the dominant reason for refusal, effective headroom and oldest waiter in one command.
3. Keep warm workers by target and toolchain, with disk quotas, bounded cache reclamation and a tested worker readiness check. Record the candidate digest, exact compiler receipt and artifact digest together so a fresh hosted WASM or native Stdio install is traceable.
4. Use small paid fixture gates for each export family and a single fresh-run acceptance command for the final routes. Reuse an independent IFC parser and stable language-agnostic vectors. Retain browser, download, native and GUID/BCF evidence under one build identifier.
5. Require a preimage match to publish shared files and expose a coordinator-owned reconciliation path after disconnection. Agents can continue testing private candidates while the publisher fence stays active.
