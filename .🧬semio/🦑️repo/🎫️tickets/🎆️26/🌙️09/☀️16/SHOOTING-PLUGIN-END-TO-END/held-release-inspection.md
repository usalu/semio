# Held release inspection

The held release inspector authenticates the existing release compiler store and frozen source lane, checks physical manifest containment, enters the product lane, plans offline from the retained cut, and rechecks the plan and custody. It does not open a new compiler store, prepare a workspace, fetch inputs, repair a lock, or permit production.

The lower authored-inspection path requires a distinct authenticated checkout snapshot, an immutable lock and offline mode. It suppresses Cargo lock closing and repair, the planning memo, units hint and temporary directory creation. Normal planning retains its existing behavior.

The focused capture suite passed seven tests, including its existing normal lock-repair case and a new neutral JSON fixture validated with Ajv which verifies one original offline metadata request and no lock repair on a stale authored lock. A direct Bun import exposed the held inspection function. The full held-store execution was not run.

The installer later exposed missing lower facade exports after a partial rollback. The live-plan authored reader and completed-check generated-source verifier were recovered from g1-m04. The reader is registered only during the original plan scope and rechecks recipe and storage before returning; the verifier requires a successful original check and actual compiler and build-script evidence for nonempty generated debt. Direct lower, facade and release imports succeed. A focused JSON/Ajv fixture passed two tests covering forged plans and unsuccessful or cancelled check refusal.
