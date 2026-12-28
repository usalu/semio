# Fleet lock inspection admission fix

2026-12-28. The locked, offline, no-dependencies workspace inspection now invokes the isolated store with a checkout-relative manifest and Cargo’s separate `--format-version 1` arguments. The selected manifest is checked against the checkout before the child starts. Cargo still supplies the canonical workspace and package listing; receipt and exact-byte pin checks remain unchanged. Resolving locked metadata and stale-lock refresh retain the guarded shared store.

The recorder was updated first: run `20261228T062611493Z-79323-91077c` failed nine cases with the former shared inspection. After the change and an admission-policy assertion plus an outside-checkout test, focused Bun run `20261228T062657763Z-82994-a41jsp` passed 16 tests and 218 assertions. The shared language-neutral fixture decisions remain cross-checked with SQLite. The recorder verifies only inspection satisfies the isolated admission selector.

Native Cargo invocation `20261228T062439824Z-71538-pgv4na` succeeded using the isolated locked offline no-deps request against `🌎️hub/Cargo.toml`. Its output identifies `🌎️hub` as workspace root, reports 394 packages and 394 workspace members, and the member IDs equal the package IDs. This is a point-in-time check of that checkout, not a proof of subsequent freshness. Worker verification is owned by the coordinating task.
