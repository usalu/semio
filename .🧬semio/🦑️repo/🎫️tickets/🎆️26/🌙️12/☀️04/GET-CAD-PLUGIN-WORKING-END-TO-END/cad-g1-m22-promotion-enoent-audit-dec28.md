# g1-m22 promotion ENOENT audit — 2026-12-28

## Read-only observations

At approximately 11:52 UTC, repo fleet why-not-ready g1-m22 --json returned a fresh worker observation and two distinct failure records:

- The worker serves the previous implementation state 8e2a1a7cc583 and reports a bundle failure from 1,184 seconds earlier at 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🔌️backend/🟦️.ts:0. The associated error is ENOENT for 🧰️framework/🛍️products.
- The separate saved lastCause is a native frozen Cargo preflight failure for unresolved module peaks in host-capacity/🦀️cargo-grant/🦀️.rs. This is older and does not establish that the current bundling failure is the same defect.

An authenticated repo mesh read to g1-m22 for the exact backend source path succeeded. The worker live tree returned 29,778 bytes, SHA-256 9953d296b3810d3c579db08756ed37c06d9997757fefc362604e3c4494fffa29. The local source path exists and is 30,616 bytes, SHA-256 657b51a602048926d93504520795f68a21ceba9deed2d2749cd158e6681ce067. This proves that the leaf exists in the worker's live worktree, but is a different revision from local. It does not prove whether the failed immutable bundle snapshot included the path.

Read-only fleet status for g1-m22 reported sealed mode, zero drift and zero blocked entries across the listed sealed entries. Its source-reader summary had a workers reader timeout after five seconds, so it did not supply the failed promotion's checkout or snapshot digest. The generation section was null. The worker still serving prior state is consistent with the system's fail-closed behavior.

## Assessment

The evidence does not establish a permanent manifest omission in the CAD/source route: the leaf is readable from the worker live tree. It also does not establish a transient-only failure: the failed bundle snapshot is not directly inspectable through the returned readiness or sealed status, and the worker source bytes differ from local. The narrowest supported statement is a promotion/bundle failure in a source state that is not byte-identical to local, with the exact failed snapshot contents unverified.

The current error names the top-level products directory rather than the backend leaf. That could reflect a missing directory in the worker's captured bundle or a transient/inconsistent materialization; no exact snapshot evidence discriminates these. No source path, manifest or lock defect was proven.

The local official status and mesh-read paths are read-only. Fleet help offers mutating mesh verbs such as restart-replica, restart-ready, rebaseline, adopt and collect, but none is a read-only repair for this ENOENT. No promotion, restart, source sync, or large admission was attempted. Given the local 2 GB publication admission is unavailable and the target snapshot cannot be inspected, there is no justified safe repair to execute in this audit.

## Evidence commands

- repo fleet why-not-ready g1-m22 --json
- repo fleet status --json --origin=g1-m22 --section=sources
- repo fleet status --json --origin=g1-m22 --section=sealed
- repo fleet status --json --origin=g1-m22 --section=generation
- Authenticated repo mesh read of the backend source path from g1-m22
- repo tools exec --light python SHA-256 and size of the local source path

No worker, replica, promotion, source, process, or capacity state was changed.
