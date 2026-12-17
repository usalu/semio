# TS regressions 2026-12-15

## 1. sourcing-paths.test.ts (258 > 256)
Root cause: the deepest Sourcing file (extensions/🪟️sourcing-module-windows/...core3.wasm, 258 UTF-16 units) outgrew the budget. The prefix is state/b/p/m/c/<64-hex cut>/instances/prototype/<ownerKey>/sourcing; the cut segment and emoji folder names grew the tree, leaving the 16-hex owner key as the cheapest derivation to shorten.
Fix: `ownerKeyLength` 16 -> 8 in `♻️activation/🪪️instance/🧬️schema/🔣️.json` (-8 chars, deepest path now 250, margin 6) and the four `ownerKeys` vectors in `🪪️instance/🧪️tests/🧫️fixtures/🔣️.json` truncated to 8 hex (the TS and Python tests read the length from the schema). Test budget unchanged.

## 2. completion-group.test.ts
Root cause: test drift, not a lost production refusal. Production split `withPreparedBrowserCompletionsV1` into a shared `withBrowserCompletionsV1` (also used by `withRetainedBrowserCompletionsV1`) and made the factory-roster lookup `requirePreparedComponentFactoryRostersV1` a port. The test extracts functions by AST name, so the extracted wrapper called an undefined `withBrowserCompletionsV1` and even the accepting case failed. The stale `{requireSharedEmitterPin:true}` argument no longer exists in the signature.
Fix in `completion/🧪️tests/completion-group.test.ts`: extract `withBrowserCompletionsV1` too, add the `requirePreparedComponentFactoryRostersV1:async()=>[]` port, drop the stale option. All 8 mutation cases (missing, mixed-cut, mixed-profile, browser-bytes, changed-completion, emitter-pin, null-pin) are refused as the fixture requires.
Same drift fixed in sibling `factory-consumer.test.ts` (extract list only).

## Results (repo test-file)
All 5 tests in instance/🧪️tests and all 8 in completion/🧪️tests pass (12 files, plus factory-consumer re-run after fix).
