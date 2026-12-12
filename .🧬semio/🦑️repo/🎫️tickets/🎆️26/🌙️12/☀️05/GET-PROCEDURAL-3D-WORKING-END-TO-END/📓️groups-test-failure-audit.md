# 📓 Groups Test Failure Audit: "Native storage child must be the sibling"

Read-only, code-reading audit. No tests or builds were run, no files were edited, no state-changing git commands were used.

## Verdict

Not caused by the change. The failure is a native-image setup precondition (the child directory's path shape), which runs before and independently of `runClosureReadCohortsV1` and the new `expected` predicate. The `♻️groups` tests do not pass the new parameter, so its default (`undefined`) is the only value they can see. The most likely trigger is the scratch checkout's directory layout, which I did not trace, so this stays an environmental cause until someone checks the scratch path against the sibling rule.

## Where the message is raised

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📍️sibling/🟦️.ts:22` (TS): `requireNativeStorageSiblingV1` throws `Native storage child must be the sibling <parentBasename>-<hash> of its parent directory`.
- `.../📍️sibling/🦀️.rs:53` (Rust twin, same text).

## Trigger condition

- `nativeStorageSiblingHashV1` (`📍️sibling/🟦️.ts:15-19`) returns `undefined` unless the child's `dirname` equals the parent's `dirname`, and its `basename` is `basename(parent) + "-" + hash`.
- The hash must match `^[a-f0-9]{40}$` (`📍️sibling/🧬️schema/🔣️.json:9`).
- So any native child whose directory is not the exact sibling `<parentName>-<40 lowercase hex>` throws. A scratch checkout with a different parent name, a nested child, or a non-hex or wrong-length suffix would hit it.
- Callers in the setup path include `requireNativeStorageChildPathV1` (`📋️contract/🟦️.ts:57`), which passes the child through `requireMaterializedPathV1`.

## Can the changed code affect it?

No, by reading:

- The `expected` predicate is a new optional parameter on `runClosureReadCohortsV1` (`📡️session/🟦️.ts:44`). It is consulted only inside `guarded()`'s catch, as `expected?.(error)` (`📡️session/🟦️.ts`, `const guarded` in the channel callback). It runs only after a cohort worker has started, never during native directory setup.
- `captureClosureProof` passes `error=>error instanceof ClosureRetirementWindowExpiredV1||error instanceof IncompleteClosureRefusalV1` as the last argument of the cohort call (`🧾️closures/🟦️.ts:91`). That predicate only changes which error is rethrown, not whether an error is raised, and it never matches a sibling-path error.
- The working-tree diff in `🧾️closures/🟦️.ts` also adds a `captureDeadline` argument to `captureClosureProof` and the `ClosureRetirementWindowExpiredV1` class (`🧾️closures/🟦️.ts:31-32`). Neither touches the sibling helpers.

## Do the `♻️groups` tests call the changed API?

- `🧾️closures/🧪️tests/♻️groups/🟦️.ts` imports `captureBuildGraphClosureProofV1` and the retirement functions from `../../🟦️.ts` (line 7). It calls only `captureBuildGraphClosureProofV1(image,custody)` with two arguments (lines 56, 61, 83, 84, 95).
- `captureBuildGraphClosureProofV1` forwards to `captureClosureProof(image,custody)` (`🧾️closures/🟦️.ts:89`), so `captureDeadline` is `undefined`.
- No `♻️groups` file calls `runClosureReadCohortsV1` directly. The only direct callers are under `🧪️tests/📡️session/` and `🧪️tests/🔏️admission/`, which are not part of this failure.
- The `♻️groups` tests therefore see the new predicate only as its default `undefined`, which makes `expected?.(error)` falsy. That is the same as the old behaviour.

## Caveat

I did not trace the fixture's native child creation (`withRepositoryBuildGraphPublicationFixtureV1` in `🏗️build/📥️inputs/💾️storage/🟨️.mjs`) to see which path it passes as the child. The concrete check is to print the scratch checkout's parent and child basenames and compare them with the sibling rule above.
