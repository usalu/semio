# Combined tt Cold Opening Audit

The read-only review used combined patch SHA `12577c726d40189192c8a283ebd4f26fd422b69cfb3b3b1504d0e563c4e2fa65` and its staged postimages. No build or source edit was performed.

1. `StagedExport::step_flat_opening_issued` verifies that the issued wall ordinal matches the opening host and that `placement` is present, but does not bind the supplied `u64` to that wall's emitted placement. An arbitrary or another wall's placement can parent the void and filling to the wrong product while the relationship targets the correct wall. The ordinary editor path obtains the source-ordinal entry from its paid placement rows, but the public writer method does not itself enforce that authority.
2. `ModelExportWork::step_original_ifc` returns `Progress` whenever `prepare_wall_turn` returns false, including when its retained admission, initialization, publication, or work charge is denied and no fuel or retained progress was consumed. A zero grant can therefore be reported as forward progress. Distinguish no-work denial from actual progress by comparing both relevant progress counters around the call.

The review did not execute the issued test, prove full placement parity, or exhaustively check the geometry and retirement implementation.
