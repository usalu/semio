# Browser Actor Local Interaction Authority Seam

The isolated stage `.cache/drshell/authority.ts` (SHA-256 `caf90d73a0f9fa5aa991a50514dd5960d775e08afc71d5d58ea2979ccfcb33eb`) is archived in `draw-actor-authority-stage.zip`. It admits a reserved read/cancel sequence on one pinned actor exchange, validates its Started token, sends Cancel, and returns the native five-field identity only after both exact Done receipts and the matching cancelled Closed. No pages are materialized.

A focused Bun fixture evaluated the exact saved source with the repository's actual AppCommand and AppFrame codecs. It passed three cases: read Done before Started and eventual exact closure; refusal of non-cancelled closure; and refusal of a foreign generation. No real worker run or typecheck was performed.

The exchange must exclusively own this query and preserve other traffic for its normal router. It must supply bounded wake/timeout behavior and poison or retire its exact actor on any unconfirmed exit after read admission; otherwise the native query may remain open. The result is a capture at the Started instant; later mutation must still be rejected by the native commit authority check.
