# Signed Native Layout Query Cross-Crate Review

Reviewed the live path on 2026-12-10; no additional concrete first-run failure was proven by source inspection.

- Hub check-in resolves the actual codec, prepares the pair and binds the live session actor lease before running the native relay; the relay registers its compiled origin, admits its operation, acquires the lease, and starts the registered job.
- Layout's protected routing kind is `2d.layout`; its replay identity uses parent dialect `s.layout.layout@1/*` and schema `layout.layout`. Those are different identities serving different contracts.
- The guest query wrapper retains its request while the typed factory admits pair data and the actor. It then closes the factory and request before stepping the transferred child. The replay initializer keeps its completed candidate available for the Layout query cursor.
- The guest's `state`-tagged `absent`, `missing`, and `available` response bytes match the host's tagged `OwnedOriginalQueryResult` JSON enum. Cleanup and the live session gates are checked after execution.

This review does not prove cross-crate compilation, scheduling/capacity sufficiency, actor import execution, or a positive signed socket result. The host disk admission floor continues to prevent the decisive integration run.
