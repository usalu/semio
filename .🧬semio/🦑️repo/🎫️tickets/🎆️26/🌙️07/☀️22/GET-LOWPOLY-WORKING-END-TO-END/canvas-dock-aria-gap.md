# Canvas dock accessibility fixture

The Canvas drag test imported a fixture absent from the live tree and HEAD. Its setup names the two tabs A and B. The restored fixture lists those names and targets axe rules for tab ownership, valid ARIA values, button names and nested interactive controls. Its draft-07 schema records the neutral fixture shape and values. The test passes the rule selector with a literal type so TypeScript does not widen the JSON string.

Ajv accepted the fixture against its schema and axe-core recognized every selected rule ID. The owning `repo test-file` could not run with the capacity governor disabled because snapshot preparation requires a grant; with the governor enabled it queued behind active builds and was cancelled. A direct light Vitest attempt started but produced no test result and was cancelled. The actual Canvas accessibility assertions remain unverified.
