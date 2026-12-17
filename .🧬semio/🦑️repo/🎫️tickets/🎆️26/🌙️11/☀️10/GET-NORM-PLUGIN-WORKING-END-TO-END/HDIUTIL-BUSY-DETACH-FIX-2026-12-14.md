# Busy hdiutil detach aborted an unrelated run (2026-12-14)

## Call site
The Rust image reclaim-with-wait (`reclaimRepositoryRustImageWithWaitV1`, `🧰️maintenance/🟦️.ts`) detaches the whole device (`hdiutil detach /dev/disk8`, entities[0] of the image) through `commands.run`, which is a tracked child of the owning process (`withRequestedIssuedResourceControlV1`). The Darwin reclaim port (`♻️reclaim/🟦️.ts`) rethrows a non-quiescent busy refusal raw.

## Root cause
`captureOwnedCommandV1` throws `"<cmd> exited with status N signal null"` on non-zero exit. A rejected tracked child is recorded as the first failure of the Original process scope (`🏃️process/🟦️.ts` line ~288), which closes admission for the whole run, even when the reclaim wait catches the error and only reports a skip. A concurrent `repo cargo` build held the rust image, so `hdiutil detach` answered status 16 `Resource busy` and the unrelated `accept-release-norms` run failed with `First failure: ... status 16`.

## Fix
- `🍎️image/🔁️detach/🟦️.ts`: new `createNativeImageCommandDetachPortV1` (exact detach command, holder census, cancellable wait); re-exported in the packages entry together with `detachNativeImageWithRetryV1` and `nativeImageDetachSleepV1`.
- Reclaim wait: the plain `hdiutil detach <device>` now runs through `detachNativeImageWithRetryV1` on an untracked `captureOwnedCommandV1` (declared back-off, bilingual waiting notices naming holders, cancellation via `check`, never forced). A still busy image ends as a plain bounded refusal that the existing wait handler reports as `reclaim-failed` skip, so the busy refusal is never a failed tracked child.
- `🔗️attach/🟦️.ts`: the `finally` detach of the semio-trim sibling-volume recovery no longer throws, so a busy detach can never mask the primary operation.

## Tests
Added two tests in `🍎️image/🔁️detach/🧪️tests/🟦️.ts` with a status-16 runner: busy x3 then success (4 detaches, 3 waits, no `-force`) and permanently busy (exactly `maximumAttempts` detaches, bilingual "never forced" refusal, no `-force`).
Result: both detach tests pass (see the follow-up section below for the importer typecheck and test-file verdicts).

## Files changed
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🧪️tests/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔗️attach/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧰️maintenance/🟦️.ts`

## Follow-up: four TS2769 typecheck errors in importer tests (2026-12-14)
Cause: not the busy-detach change. Three were type drift between tests and the current types (untyped `bun:sqlite` oracle rows returning `unknown`/`T | null`, `null` vs `undefined` in an oracle comparison, JSON `string` kinds against the enum-typed `storageGrowDecisionV1().kind`, `string[]` vs `ImageKickRefusalV1[]`). While verifying, the `signal` test also exposed one real implementation drift in `🧰️maintenance/🟦️.ts`: four image command runners (kick port `run` in the online kick and in the grow kick, and both shard Darwin lifecycles) still passed the derived adapter signal beside `control` to `captureOwnedCommandV1`, which the contract forbids ("Owned capture requires its original signal").

Fix:
- `🎚️signal/🟦️.ts`: oracle query typed `query<{outcome:string},{$adapter:string}>` and `get(...)!`.
- `🧾️kick-refusal.test.ts`: `expect<string[]>(...)`.
- `growth-command.test.ts`: oracle value `?? null`.
- `reserve.test.ts`: `expect<string>(...kind...)`.
- `🧰️maintenance/🟦️.ts`: those four runners now use `repositoryImageCommandRunnerV1(control,directory,output)`, which issues the adapter signal through the Original control.

Verdicts: `repo typecheck` on the 4 test files plus the maintenance file passed (12 files, 7 importers); `repo test-file` on the 4 files passed, 4 of 4 (the `signal` file 2 of 2 after the runner fix).
