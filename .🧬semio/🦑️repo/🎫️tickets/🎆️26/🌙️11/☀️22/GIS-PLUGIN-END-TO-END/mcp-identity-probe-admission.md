# MCP identity probe admission

The bounded read-only source fingerprint and native staging used the same broker exclusive key. A long builder could prevent another process from computing its fingerprint to join the existing exact-identity flight, even if the host had capacity. This is a source-level contention scenario, not an established explanation for any observed waiter.

The closed admission-purpose schema now distinguishes the read-only probe from publication. The dev identity call selects the probe key; staging retains its prior key and exclusivity. Both still use the host capacity gate. Source/toolchain/prerequisite checks, fail-closed unknown-identity behavior and post-flight identity recheck remain unchanged.

The existing cross-process broker fixture now starts a probe while the same-manifest staging grant is held and checks key distinction against SQLite, in addition to the existing serialization and cancellation cases. Managed light Bun run 20261220T193714945Z-73325-fuvn43 passed one test with 15 assertions. The duplicate normal test-file request remained pre-admission and was cancelled after that verdict.

The flight fixtures were corrected to model the existing fail-closed behavior: an unverified identity executes independent work without scheduler submission. The synthetic scheduler worker has no publication gate, so its independent leaders may overlap; publication exclusivity remains tested by the actual cross-process staging gate. The managed six-file regression run 20261220T193945802Z-87882-hgv5f3 passed 10 tests and 90 assertions.
