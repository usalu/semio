# Grid 3D Empty Preview

The exact linked component 325625c0ad71cf3bda7d7a35c497722a476d66571e66cc970f402c27399bf0a9 reached Finalized with 47 decided cells. The Preview surface stayed unsolved with zero instances for 30 seconds; the captured screenshot also shows an empty Preview. The SQLite expectation enumerates 47 unmasked cells. There were no browser exceptions or ownership errors. This is a visible result-publication failure, not merely a missing DOM attribute.

The fill job dispatches commit-fill after preparing its terminal tick. The retained editor command validates the payload source revision and emits SetSolve as an app transient; the Preview renders a live or transient payload only if its revision matches. Which step fails remains unproven. Earlier trace scripts assumed host instrumentation strings that are no longer present, so the ticket-local trace was adjusted to run against current host sources. A hash-verified replay on port 6254 is pending.

## Observed handoff

The verified 6254 trace showed commit-fill emitted during LocalInteractionQuery and parked in pendingTurnEffects. The Preview stayed at zero after finalization and a 15-second wait. Escape caused the next invocation to consume the parked effect and the Preview then reported 47 solved cells. This establishes that publication was delayed by a non-invocation host-effect handoff.

The host now partitions non-invocation effects through its existing bounded unsolicited-effect lane and exposes the lane subscription to the shell. Invocation and media-owned receipts remain with their consumers. The existing language-neutral partition fixture, independently checked with SQLite, passed 23 assertions. A normal authored replay against the same staged bytes on port 6255 is running; it does not press Escape.

The normal authored replay on port 6255 finalized with all 47 instance identifiers matching SQLite and solved 47/47, and completed the viewer/editor role round trip. It did not issue Escape. The runner is completing its post-run served-core hash checks.

The verified runner exited zero after rechecking served core hashes. Raw component SHA-256 remained 325625c0ad71cf3bda7d7a35c497722a476d66571e66cc970f402c27399bf0a9 and staged inventory remained a9de00f8cbb9d5e7094f565f4b217b5e827dc7e0d07ae0ab943b9a067cb4b425.

The scoped TypeScript check found an unrelated extra third argument to serializeUiRefreshForActor in module-loader. Its declared contract accepts only actorId and callback; removing the unused argument preserves the tested JavaScript behavior. The scoped check is being rerun.

The scoped renderer unsolicited-effect TypeScript check passed with exit 0.

## Rendered geometry and directional rules

An independent SQLite check of the prior successful browser capture found correct positions and scales for its nonuniform grid but ten invalid vertical neighbor pairs. The authored blocks asset states its asymmetric stack as Top rules; the world scene uses Y as vertical. Face6 orders offsets +X, -X, +Y, -Y, +Z, -Z, while the domain mapped Top to +Z and Back to +Y.

The mapping and documentation now assign Top/Bottom to +Y/-Y and Back/Front to +Z/-Z. A language-neutral fixture covers all six signed directions; the SQLite stencil check failed on Top before the change and passes afterward. A native test compares the fixture with the actual Face6 offsets and reciprocal pairs. The existing final-fill native test now checks all 31 vertical neighbor pairs directly against the authored rules. Native and newly linked browser results remain pending. The original component evidence remains a valid handoff check but fails the new rule oracle.

The independent vertical-rule check also confirmed the old result obeyed the Top allow-list along Z (35 pairs, zero violations), while violating it along Y (31 pairs, ten violations). The checker accepted an independently constructed valid 47-cell scene. One repository-managed Cargo job is submitted to run both focused native axis and completed-fill tests; no Cargo.lock or manifest was changed.

A focused native witness compiled the exact production domain index/opposite methods and engine Face6 offset method with pinned Windows Rust. All six authored direction vectors and their opposites passed. The public domain vocabulary docstring now agrees with the rendered X/Y/Z convention. The replacement component has resumed real compilation in the existing WFC lane. This witness verifies the two production definitions and the shared fixture, while the exact full component and rendered Grid 3D solve remain pending. [Native witness](verify-wfc-world-axis-native.mjs)
