# Install Source Cut

## Intent of the 03:57 change
`awaitCompilerProductLaneV1` (compiler `🟦️.ts`, HEAD eb2e735fa3c) binds every invocation-bound lane key to a verified held cut (digest and root) and refuses an invocation with no cut (`Original source cut required`). Two authorities existed: playground (`sourceCut`) and ordinary descriptor (`ordinarySourceCut`). The frozen release cut, which `buildFrozenRepoReleaseV1` passes as `sourceRoot:cut.root`, was never given a token, so every release install was refused. `git diff HEAD` is empty because the change is already committed.

## Fix
- New module `📦️artifacts/🏗️native-build/🧊️release-lane/🟦️.ts`: `withFrozenReleaseSourceLaneV1` verifies the held checkout (root, digest, origin = workspace) and issues a token bound to invocation and control; `requireFrozenReleaseSourceLaneV1` verifies it (live, same invocation, descendant control, same caller checkout).
- Compiler `🟦️.ts`: new exported `requireHeldSourceCutV1` is the single place for all three authorities and the refusal. It replaces the two duplicated inline blocks (lane wait and store product). Exactly one authority is accepted. The release authority is accepted only for the `artifact` producer.
- native-build `🟦️.ts`: new `releaseSourceCut` option, checked against the physical source root, and forwarded to both lane consumers. `artifactSourceCut` is now forwarded as a playground `sourceCut` too, because it hit the same refusal.
- Release `🟦️.ts`: the Cargo compile runs inside `withFrozenReleaseSourceLaneV1`.
- Tests: `🧪️tests/release-source-lane.test.ts` and `.json` (10 fixture rows: 3 authorities, no cut, none, conflict, wrong producer, no invocation, forged token; SQLite oracle for the count rules; token expiry, sibling control and digest and root mismatch). Two stale peer tests were updated to the held-cut design: `ordinary-descriptor-lane.test.ts` (now returns the digest too) and `source-product.test.ts`.
- `SEMIO_LANGUAGE=en repo test-file` passes: release-source-lane, ordinary-descriptor-lane, source-product, held-artifact-scheduler.

## Install
`repo run repo-mcp:install` no longer fails with "Original source cut required". After two exit-75 retries (peer promotion busy, memory preemption) it reached Cargo planning and failed after about 8 minutes of planning with a new, different error: 516 selected Cargo compiler paths exceed 256 characters (`.cache/compiler/darwin/parent-<sha1>/m/u/l/q129280/z/uuuuuuu/<rcgu name>`, 271 characters at this 26-character workspace root). It also noted that the Cargo.lock refresh cannot settle offline (`rusqlite` not in the shared registry), which is the cold-registry area of g1-server-221.
The install did not complete or publish, so `test-rust semio-framework-repo-blockers` was not run.

## Blockers
- g1-server-220: resolved (the source-cut cause).
- g1-server-226: new, blocking. Shorten the darwin compiler lane layout so unit paths stay below 256 characters.
- g1-server-221 and g1-server-222: not handled.
