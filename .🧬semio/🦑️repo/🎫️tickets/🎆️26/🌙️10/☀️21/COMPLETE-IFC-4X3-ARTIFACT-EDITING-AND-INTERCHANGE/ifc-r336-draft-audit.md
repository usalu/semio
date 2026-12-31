# R336 draft lifecycle audit

Audited the ticket overlay against installed R335 preimage and the stated R336 output e7a94e2cdc4db7b3d7a1ad86f6f0efb344cb29c875ca73f3948ea26800b929bf. This is a static review; no browser test was run for this audit.

## Actionable: depth apply destroys a different inspector draft

On an IFC4 column, inspect an earlier-edition property and change its value without applying it. Enter a valid depth and apply it. The depth apply handler stages and publishes the change; stageColumnDepth invokes showEditionEdit with kind column-depth. The latter calls earlierProperties.invalidate() for this kind, and earlier-property-panel.ts invalidate resets the panel and draft. There is no confirmation or preservation of the property draft in the depth handler. This silently loses an unrelated user input. The R336 browser cases exercise depth alone and do not cover simultaneous property and depth drafts. Preserve and reauthorize the draft across depth publication or guard and explicitly confirm its discard; add a browser regression checking both the property text and exact exported depth.

Evidence: composed app.ts lines 4860–4864 and 4775–4782; earlier-property-panel.ts lines 210–212. These app line numbers refer to the R336 composed output, not the installed R335 preimage.

## Coverage gaps

- History: the overlay includes depth in pending/snapshot state and clears it only on a fresh accepted history confirmation, but the R336 browser tests do not exercise keep versus confirm, failed or cancelled history, or exact undo/redo bytes with a depth draft. Confirmed discard clears before asynchronous replay, so test failure/cancellation semantics explicitly.
- Dirty-target freshness: snapshot and epoch checks include depth and reject changed drafts when a pending navigation or history confirmation resolves; the tests cover ordinary keep/discard but do not mutate a draft while an intent is pending or exercise stale confirmations.
- Reload/drop: depth is counted as a pending diagnostic draft and input arms unload protection, but the new cases do not assert the beforeunload guard or drag/drop replacement keep/confirm.
- Decimal grammar: the existing R336 cases explicitly verify leading decimal, decimal comma, exponent with decimal point, integer normalization and exact exports in English and German; no additional defect was identified in the static review. Test boundaries beyond those cases separately if required.

## Existing preservation pattern

The narrow app owner is showEditionEdit, at the existing earlierProperties.invalidate() condition (composed app.ts:4778). That condition already retains a dirty earlier property panel when material-name, type-material, or material-replacement publishes. Extend that same dirty-draft exception to column-depth, rather than resetting it. The panel retains its captured revision, so any later property write must still pass its existing revision/eligibility checks; a subsequent inspect goes through switchGuard and asks before replacing a changed draft (earlier-property-panel.ts:161). This is preservation with stale-revision refusal, not automatic rebasing: verify that the visible draft survives and a stale proof/write cannot commit after depth changes the revision, then verify the guarded reinspection flow. The current draftState snapshot is only used for intent freshness comparison; it is not a rehydration API.
