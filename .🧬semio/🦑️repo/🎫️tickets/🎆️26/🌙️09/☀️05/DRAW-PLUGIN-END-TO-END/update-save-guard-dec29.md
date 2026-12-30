# Update save guard

The mounted shell regression failed before the change: update preparation remained pending after a write failure or owner unmount (2 failures, 13 passes). The guard now rejects those in-flight attempts; a retry stays pending until the current save succeeds. Failure lookup is restricted to attached document owners.

The React suite config run through `repo tools exec --light vitest` passed 16 tests, including the neutral JSON cases validated with Ajv. An unmounted owner rejects an existing hold; this alone does not establish safety for a later retry after the owner has disappeared.
