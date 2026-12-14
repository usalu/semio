# LOK: lock-order warning (hold-and-wait, leases)

## Finding
- Reported by `repo doctor` (leases owner); record from `repo leases status --violations=20`: a task asked exclusively for `artifact:<store>/published/3fa93138223319819d7c/release` (the published `repo` CLI release directory) while holding the exclusive `["cargo-target-recipe-v1", <target>]` lease (class cargo-coordination, rank 2), refused after 15 s. The holder was process 14691, `run repo-mcp:build`.
- Cause: `withRepositoryPublishedCargoExecutableV1` (caching/artifacts/native-build/published) held `artifact:<published dir>` shared for the whole consumer callback (a complete `repo run ...` of the published binary). A builder publishing the same destination (stage in `buildCargoArtifacts`, inside its exclusive recipe lease) must wait for that consumer for its whole lifetime; a consumer that itself builds waits for the recipe lease: a real lock cycle, broken only by the 15 s refusal. Declared order (cargo 2 before artifact 6) is right; the consumer-side long hold was the defect.
- Fix (root cause, no policy edit, no suppression): the consumer verifies the published executable under the shared publisher lease, pins its bytes into the immutable digest directory `<store>/pinned/<manifest hash>/<mode>/<digest>` (existing `stageExecutableDigestV1`, retiring unheld siblings with `retireArtifactDirectoriesV1`), releases the publisher, and holds only the shared lease of the digest directory (which no builder ever requests) while the callback runs, re-verifying the pinned bytes before and after. Publication of the destination never waits for a consumer.

## Files changed
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🟦️.ts
- same folder 🧪️tests/🟦️.ts (law: a republication of the publisher completes while a consumer runs, consumer path is outside the publisher, pinned copy still runs)

## Verified by
- `repo typecheck` of the module: only error is pre-existing and not mine (published/🧪️tests/handoff.test.ts imports missing `publishedCargoExecutionEnvironmentV1`).
- `repo test` of published/🧪️tests/🟦️.ts: 1 pass, 0 fail, 13 expects (50 s). No cargo / Rust test run.

## Not done
- The old violation row stays in the registry until it is pruned; recurrence only shows after the library change is live (the TS library is loaded by the installed repo / mcp: install request).
- Callers other than the test were not changed (the callback now receives the pinned path under `<store>/pinned/...`, not the published path); consumers using siblings of the path were grepped for and none found.
