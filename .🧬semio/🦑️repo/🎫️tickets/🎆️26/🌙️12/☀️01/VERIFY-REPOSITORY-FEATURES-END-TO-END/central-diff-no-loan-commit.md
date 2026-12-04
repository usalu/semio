# Reply-Driven Commit Without Original Loan

The central retained diff owner now exposes an opt-in reply-driven commit and recovers its existing route with no original-controller loan. The default typed commit remains synchronous. Store selects the reply-driven path when requested and recovers a pending commit before closure, choosing the same loan status as the pending route. The original controller loan is held outside the semantic action enum so that ordinary actions do not inherit an invariant controller lifetime.

The focused `audit-central-no-loan-commit.py` extracts the live commit method, Flight, and routing macro and passes pending invocation, foreign issuer, wrong mode, changed body and work, and same-invocation recovery after cancellation. The test uses shaped dependencies; the shared native seal remains necessary for integration validation.

The original-loan and no-loan methods now share validation, receipt accounting and cancellation handoff. This removes 2,280 bytes from the replication unit. Both original-loan and no-loan actual-source shaped harnesses passed after consolidation.
