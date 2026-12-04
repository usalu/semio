# Replay Operation Receipts

The two reported 28-versus-29 failures counted only ArtifactMutationSource::advance calls. The neutral physical law counts the separate projection handoff too: after 28 advances the ready source still owns its projection; source.take moves it into the receiver with one copied item and the quoted copied bytes. Both tests now count and assert that distinct handoff receipt. The neutral expected cost remains 29.

The previous pending-original-post test assumed a u64 self-projection would start a callback without replying. Its actual blanket OriginalSourceProjection implementation completes the projection in one paid action, so the tested pending callback is unreachable with that fixture. The corrected law captures a settled original Post receipt with positive receiving work before transfer, verifies a short transfer grant leaves it unpaid, and closes it through original retirement, comparing the returned candidate and terminal state against the same neutral JSON. This covers pending receipt cancellation, not recovery of a genuinely pending callback; a separate injectable source authority is needed for that law.

No Cargo test or rebuild ran. Required focused package is semio-os-store-replay-operation; run original_semantic_factory_matches_neutral_outputs_and_exact_physical_turns, original_zero_work_loan_preserves_native_constructor_and_transfer_owners, and settled_original_post_receipt_cancels_with_its_receiving_work, plus its existing neutral TypeScript oracle.

## Neutral oracle fixture location

The registry-birth fixture moved into the registryBirth field of the value snapshot-read fixture. The similarly named store owned-emission birth fixture has a different schema and is not the registry FIFO law. The native replay oracle now reads the matching field, still validates the original registry schema, and still checks queue order independently with SQLite. The repo-managed Bun invocation of verifyNativeSemanticPreparation passed. No other path drift appeared in that invocation.
