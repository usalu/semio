# Fleet lock resolution

The managed Cargo metadata check now resolves the complete dependency graph offline. The launcher retains the existing path-only lock policy and can refuse when it cannot make the lock current; the pre/post digest continues to distinguish current from refreshed.

The focused regression models the observed stale lock: no-deps metadata succeeds while full resolution refuses. Before the fix, run 20261220T072722731Z-94172-9sh891 failed both the exact argument assertion and the stale-lock control. After the fix, run 20261220T072736005Z-94536-sdxhlf passed all four lock tests (29 assertions). This is a mock of the independently observed Cargo behavior, not a new real Cargo invocation.

Changed: remote-operation/📌️pins/🔒️lock/🟦️.ts and remote-operation/🧪️tests/🔒️lock/lock.test.ts.
