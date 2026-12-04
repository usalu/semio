# Actor Preissued Receipt Boundary

The current native `OriginalActorCall::receipt` passes physical `receipt_spent` to `RetainedTurnInput::return_original`, which requires each physical axis to fit the current turn grant. The focused `actor_wire_receipt_preserves_preissued_redemption` exercises a genuine return preissued by `OriginalCallerReturnPlace`; its current-turn physical copies can exceed the remaining fresh grant because the return was already funded. The scalar receipt rejects this case.

A scalar adjustment is not an authenticated fix: `OriginalActorCall` has public fields and `RetainedTurnReceipt` holds only nonnegative physical `spent` and remaining grant, without the prior Source-held balance, issuer identity, or a signed release. The existing Source-owned SRE journal has those inputs, but it is not wired into the native call and both browser stock owners. Correct settlement requires authenticating the actual preissue and its ordered redemption at each stock owner while preserving the physical receipt; accepting an arbitrary reserved count would create authority.

The isolated `G:/t/actor-wire` test attempt uses one Cargo job, a 1536 MB scheduler reservation, the current source, and the `semio-framework-actor-retained-context` library test. An older binary is not evidence that the current source was compiled.

The warm target proved substantially invalidated: the one-job run rebuilt many framework value, JSON, DSL, and job dependencies, and was cancelled before it reached the actor test to respect the small compile budget. No current-source pass or failure is claimed. The partially refreshed target may reduce a later dedicated rebuild.
