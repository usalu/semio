# Fleet Partial Readiness Audit

## Feasibility

Treating partial global rows only as origin hints, then admitting solely an exact origin re-read with the complete ordered named-worker receipt and rechecking ready and platform, can preserve the existing readiness trust boundary. The receiver still verifies the requested replica cut and other custody. Partial rows alone cannot authorize an action.

The observed error does not establish that the global collector emitted a partial readiness frame. The checkout replica sets its snapshot only on a complete readiness callback and emits the same incomplete-observation error both for an explicit complete:false frame and for no readiness callback. The recorded viewer-coordinate-fleet-any log contains only that error. The native collector marks readiness incomplete when the origin enumeration is incomplete or exceeds its declared caps of 512 origins or 2048 entries. The current origins directory has 19 entries; this observation does not rule out an enumeration failure, but gives no evidence of a cap.

The proposed extra exact read also uses the same eight-second replica phase as enumeration. A slow or absent readiness frame can leave no time for it. The reported named-worker route independently lacks a launcher-bound reader, so this fallback is not shown to unblock the actual run. Unbounded parallel native readers would risk increasing load; adding arbitrary time or concurrency bounds would require a separately designed policy.

## Decision

No source change or test run: the evidence does not establish a safe small fix that addresses the observed failure. Capture native readiness frames, child completion and timing through the owning instrumentation and verify a valid launcher-bound reader first; distinguish explicit incomplete enumeration from absent output. If actual partial rows and usable named reads are demonstrated, add a neutral fixture with a SQLite or equivalent oracle covering exact origin, changed readiness/platform, missing or incomplete receipts, timeout and cancellation, then validate the candidate-only recheck under a declared resource budget. No Hub or collector was interrupted and no fleet action or build was dispatched.
