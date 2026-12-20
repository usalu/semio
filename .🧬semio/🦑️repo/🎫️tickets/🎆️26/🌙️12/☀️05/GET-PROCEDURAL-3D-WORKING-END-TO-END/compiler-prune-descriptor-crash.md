# Compiler prune descriptor crash in the playground boot

## Root cause
- Between retries the budget prune (`retireInactiveCargoStoreV1`, reached through `recoverCompactCompilerHeadroomV1`) takes the exclusive compiler custody and runs one lsof census of the store.
- `assertNativeCacheDescriptorCustodyV1` threw a bare `Error` ("Compiler store has foreign open descriptors {json}") because a rustc or cargo that the admission broker had just ended still held a file under the store while it closed.
- No caller handled it. `deferPruneContention` covered only lease contention, so the throw left the stage and killed the boot.

## Fix
- (a) `observeNativeCompilerCensusV1` repeats the complete census (capture, mount scope, names, custody) up to 20 times with 500 ms backoff (schema `ForeignHolderSettlePolicy`) while only a foreign holder refuses it. Cancellation, any other refusal and a lasting holder still end it, so truly foreign holders are still refused.
- (b) After the attempts: with `deferPruneContention` the pass is skipped, the retire returns `undefined` and says `pruning.deferred-foreign-descriptors` (en/de). Without it the refusal is the declared `refuseCachingV1("refused","pruning.foreign-descriptors-hold-store")` (en/de, cause kept).
- The refusal is now the typed `NativeCompilerForeignDescriptorErrorV1` with the bounded `diagnostic`, same message text.
- (c) The bare "Error" header: JSC builds the stack header lazily from the message at first `.stack` read, and the stage child prints `error.stack` only. I did not find which layer blanked the message; a plain throw of this error keeps its header in Bun 1.4.2. `playgroundStageFailureV1` now always leads with `name: message` when the stack lacks the message.

## Files
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/💾️cache/📂️descriptors/🟦️.ts`, `.../🧬️schema/🔣️.json`, `.../🧪️tests/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/💾️cache/📂️descriptors/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧹️pruning/🏪️budget/⚙️execution/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📖️texts/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🟦️.ts` and `🧪️tests/isolation.test.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/💾️cache/🧪️tests/🟦️.ts` (refusal test extracts the new class too)

## Tests (bun 1.4.2)
- descriptors tests: 4 pass; cache "compiler descriptor refusals" test: pass; stage tests: 11 pass.
- Pre-existing failures not touched: cache tests that need a script invocation, `existing.test.ts` ajv ref `#/definitions/Absent`, caching texts "reset.current-intent-changed is unused".
