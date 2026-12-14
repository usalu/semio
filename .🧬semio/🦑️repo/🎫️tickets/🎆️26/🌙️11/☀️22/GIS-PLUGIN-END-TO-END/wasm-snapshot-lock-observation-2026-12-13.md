# WASM Snapshot Lock Observation

Ordinary WASM production can compile a verified retained run source rather than the live workspace. Checkout snapshot settlement may refresh `Cargo.lock` inside the staged copy without changing the live lockfile. Recording that settled lock as a workspace-relative observation and later comparing it to the live lock would report a source change even when no new edit occurred; a rebuild from the same settled snapshot could repeat the mismatch.

The ordinary repository WASM policy now permits the optional discovery record only when its verified source root is the live workspace root. Snapshot production still admits and rechecks authored facts and absent paths through compilation and publication, and still emits the diagnostic fingerprint, but omits the portable record rather than claiming the snapshot observations are live observations. Direct prepared-cut production keeps its existing cut-scoped behavior. This is a conservative limitation: ordinary snapshot-built packages do not gain source invalidation from this record.

The language-neutral fixture covers a same-root build and a settled snapshot with different lock bytes. Two authored `bun:test` cases passed under registered Node with the test-only runner hook. An independent Ajv schema test was authored but not run while the dependency store was unavailable. No Cargo build ran.
