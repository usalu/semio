# Release Preflight Handoff and Command Boundaries

The release owner exposes `inspectFrozenRepoReleasePlanV1({workspace, invocation, control, store, replay})` for an operation that already carries its live release-mode compiler store and a retained cut root and digest. It checks store authority before opening the existing snapshot holder. The cut owner rechecks its receipt and admits the actual frozen token only around the authored inspection. The handoff forwards the same original workspace, invocation, control and store to `inspectHeldRepositoryCargoReleaseV1`. Production and inspection share the canonical Repo frontend manifest and the `--bins` selection. The installer continues using its original scoped producer, binary selection and publication path.

## Public Route Boundaries

- `repo preflight` accepts repository paths and evaluates host facts, graph laws, tools and source limits. The toolchain observation scope in `📚️library/🏗️build/🩺️preflight/🟦️.ts:104` does not carry an issued compiler store or a frozen release token.
- The release module's `checkFrozenRepoReleaseV1` sends a retained request through `runRepositoryRetainedCargoCheckV1`. The latter runs the managed Cargo frontend, including compiler capacity, and enters the normal compiler lane/store in `📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🟦️.ts:36-54`. Repurposing that check would change its type-check contract.
- The native `repo cargo` relay owns its Rust retained source and process scope. A checkout path, cut digest, lane directory or Cargo environment cannot mint the JavaScript `FrozenReleaseSourceLaneV1` or `RepositoryCompilerStoreV1` expected by the authored-plan owner.
- `preflightExistingRepositoryCompilerV1` observes existing case capability and lease evidence. It does not hand out a live store. `withRepositoryCompilerStoreV1` can reuse a matching active store from its private asynchronous context, but on a miss its normal path enters managed toolchain, native compiler and storage setup. A check of the boolean `compilerStoreRetainedV1` alone cannot guarantee invocation and control compatibility or rule out that fallback.

The small handoff is available to an in-process owner today. A standalone command needs an explicitly read-only runtime owner that either holds a compatible compiler store already or can borrow the existing managed toolchain, partition and compiler generation without invoking any setup branch. It must issue the real store and control objects to this handoff. No public command was added.

## Evidence

The [neutral handoff fixture](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/plan-handoff.json) exercises absent store, wrong mode, mismatched digest, cancellation and successful settlement. SQLite independently selects the allowed outcome and exact path. The extracted production handoff sends the original store, invocation, resource control and token by object identity and drains the simulated cut holder after the inspection. The existing release binary-selection assertion also passed. No Cargo, snapshot capture, compiler-store provisioning or installer was invoked.
