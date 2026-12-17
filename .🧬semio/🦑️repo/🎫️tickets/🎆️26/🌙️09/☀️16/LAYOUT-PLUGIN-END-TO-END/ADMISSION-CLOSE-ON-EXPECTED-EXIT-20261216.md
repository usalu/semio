# Admission closed on an expected child exit (`lsof` status 1)

## Cause

The dev server died in `playground:stage:boot-components` with `First failure: lsof -F pc +f -- .../.cache/b/r/m exited with status 1 signal null`.

`lsof` exits 1 when no process holds a file below the path. Every caller already reads that as zero holders (`nativeImageHolderCountV1`, `held()`, the detach port `holders`, `holderCount` of `💿️image-detach`, Rust `holder_rows`). The failure was never the callers but the runner they were given:

- `repositoryImageCommandRunnerV1` (`⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧰️maintenance/🟦️.ts`) ran every command as `withRequestedIssuedResourceControlV1(control, 0, actual => captureOwnedCommandV1(...))`.
- `captureOwnedCommandV1` throws on every nonzero status, so the loan callback itself rejected.
- `track()` in `🧭️routing/📥️invocation/🏃️process/🟦️.ts` records any rejection of a loan callback in `failures` of the owner chain and sets `accepting=false`, whatever the caller does with the returned promise afterwards. The caught status 1 therefore became the run's "first failure", and the next admission ("Original process admission closed") was only its consequence.

The same runner is used for `hdiutil detach` (busy 16, retried), `hdiutil resize` (35, retried), `hdiutil info` (1, retried), so those caught, expected exits could close admission as well.

## Fix

Schema-first, declarative, no message parsing:

- `🍎️image/🔁️detach/🧬️schema/🔣️.json`: `holderAcceptedStatuses: [0, 1]` next to `holderArguments`, `backingHolderAcceptedStatuses: [0, 1]` next to `backingHolderArguments`.
- `🎛️owned-execution/🟦️.ts`: `captureOwnedCommandV1` takes `acceptedStatuses`; a listed status (with `signal === null`) resolves as the output tail like status 0.
- `🍎️image/🔁️detach/🟦️.ts`: new types `NativeImageExpectedExitV1` and `NativeImageCommandRunnerV1` (`program, args, signal?, expected?`); `nativeImageHolderCountV1`, the detach port `holders` and the backing probe `held()` pass the schema-declared statuses and no longer match " exited with status 1 signal null"; `createNativeImageExecRunnerV1` honors `expected`.
- `♻️reclaim/🟦️.ts`: `nativeImageBoundedRunnerV1` forwards `expected`; the five local `CommandRunnerV1` aliases (attach, grow, kick, shard, reclaim) now use the one shared type.
- `🍎️image/🟦️.ts`: the retirement detach runner forwards `expected` to `captureOwnedCommandV1`.
- `repositoryImageCommandRunnerV1`: forwards `expected`, and settles the loan with the failure as a value which it rethrows to the caller after the loan. A caught exit never reaches `track()`; one the caller lets propagate still closes admission through the caller's own tracked scope. The `cleanupRun` runners (maintenance, refresh) forward `expected` as well.

## Other places checked

- Caught expected exits via `repositoryImageCommandRunnerV1` (hdiutil 16/35/1 retries): covered by the containment above.
- Direct `captureOwnedCommandV1` calls without a loan wrapper are not tracked and never closed admission.
- Not changed: `💿️image-detach` (`imageRunOfThrowingV1` still maps a thrown message to a status; it is a ts/mjs/rs triple with a generated mjs) and the Rust `holder_rows` (already maps any `Err` to no holders). Their runners are now contained, so they cannot close admission. Moving them to the declared statuses needs a regeneration of the mjs and a Rust change; left as a follow-up.

## Tests

- `🍎️image/🔁️detach/🧪️tests/🟦️.ts` (26 pass): declared statuses reach the runner, status 1 thrown by a runner is no longer swallowed by `nativeImageHolderCountV1`, backing probe fails closed on status 2, the real exec runner returns status 1 output and rejects status 2 (third-party oracle: `/bin/sh`).
- `📥️opening/♻️reset/🧪️tests/🎚️signal/🟦️.ts` (3 pass): a caught status 1 and 16 do not stop the next command; an accepted status resolves as output. The test was not run red against the old runner.

## Verification addendum

- Typecheck (`repo typecheck --no-importers`, 12 changed files): one error, `🎛️owned-execution/🟦️.ts(248)`: `Property 'text' does not exist on type 'OwnedCommandAuxiliaryInputV1'`. That line is byte-identical in `HEAD` and is not part of this change (my edits are in `captureOwnedCommandV1` near line 68-78); it belongs to another in-flight edit of the auxiliary input type. All other changed files, including the detach, runner-alias, maintenance and refresh files, are clean.
- Real-image failures are pre-existing and environmental: the grow test fails at its own setup line (`tool("diskutil", ["image","attach",...])`, no edited code involved). A bare `diskutil image attach` of a fresh 64 MiB image with the same arguments hangs here until killed (90 s timeout, "diskutil: interrupted"); nothing was attached, the probe was removed. `hdiutil info` also lists a stale attachment of another test (`/private/tmp/st501/.../process-contract/real-bMfNzI/fixed.dmg`) next to the live `.cache/b/*/m` mounts, which were not touched.
