# Prototype model stage

The model descriptor stage resolves the prototype selection from the held cut and passes it to component target discovery only for the linked alternate package in prototype mode. The normal package path remains unchanged; unprepared and release alternates are rejected by discovery.

`repo tools exec --light bun -- test ./🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/🧪️tests/prototype-model.test.ts`: 4 passed, 0 failed. The language-neutral fixture includes release rejection and the test checks its acceptance decision against SQLite. Targeted repository typecheck timed out after 300 seconds without a verdict.

The narrow central owner test, `cargo check --tests`, and exact `test-rust` each timed out after 300 seconds in admission without a verdict. The fleet scheduler separately refused the check for insufficient worker reservation headroom.
