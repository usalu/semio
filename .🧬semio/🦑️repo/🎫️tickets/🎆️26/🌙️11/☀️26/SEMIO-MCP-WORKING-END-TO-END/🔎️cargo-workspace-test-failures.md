# Cargo Workspace Test Failures

## Verdict per failure
| Failure | Caused by custody change (`settle`) | Cause | Fix |
|---|---|---|---|
| `🧪️tests/🟦️.ts` `maxPublicationParses` 5 > 4 | No | Pre-existing. A HEAD copy of `🗂️workspaces/🦀️cargo/🟦️.ts` (scratch, rewritten imports) also parses the root `Cargo.toml` 5 times in `publishCargoWorkspaceMemberships`. `discoverPlan` read the root manifest twice: once as `rootDocument`, again in the `files` loop (`path === "Cargo.toml"`). The `settle` retry wrapper is not on this path (it only runs inside `preparationPlan`), so it adds no parse on the happy path. | `discoverPlan` reuses `rootDocument` for `Cargo.toml` (5 -> 4). The law and fixture are unchanged. |
| `original-control` 6 of 7 (dependency update/fetch, concurrent runs, resolver closure, deadline, unnamed) | No | Pre-existing, in `🛠️preparation/🟦️.ts` `preparedPair`: the exclusive pass that continues a shared pass runs `commit(directory)` outside the `try/catch` that calls `signal.throwIfAborted()`. A cancelled `update`/`fetch` therefore surfaced the owned-execution `RepoError cancelled` instead of the original reason. The rejection then closed the shared test Original, so the following tests failed with the same message (cascade). | `catch(error){signal.throwIfAborted();...}` around `commit`. |
| `original-control` "controlled resolver child cancellation surfaces the original reason" | No (the test only calls `cargoPreparationProgramSourcesV1`; `🧾️custody` is unmodified) | The isolated subprocess passes its body but exits 0, while the test declares that the process must end with the primary rejection `/original resolver child cancellation/`. Whether a cancelled tracked child closes the process is decided in `🧭️routing/📥️invocation/🏃️process/🟦️.ts` (`handled`/`ownedCancellation`, `linkSignalsV1`, `withContainedScriptInvocationV1`) and `🎛️owned-execution/🟦️.ts`. Both carry other agents' uncommitted edits (untracked `🪠️linked-signal/`, modified `retry-after-tracked-failure`, `owned-cancellation` tests). I could not reproduce the subprocess in isolation (it needs the harness envelope) nor evaluate HEAD's routing without overwriting the live file, so the root cause is not proven. | none: open. |

## Changed files
- `🗂️workspaces/🦀️cargo/🟦️.ts`: `discoverPlan` reuses `rootDocument`.
- `🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts`: `signal.throwIfAborted()` when the exclusive commit fails.

## Results (`repo test-file`)
- `🧪️tests/🟦️.ts`: 20 pass.
- `🧪️tests/🎛️preparation/🟦️.ts`: 4 pass.
- `🛠️preparation/🧾️custody/🧪️tests/🔁️churn/🟦️.ts`: 2 pass.
- `🧪️tests/📥️original-control/🟦️.ts`: 12 pass, 1 fail (the open item above; was 7 fail).

## Note
`cargoPreparationCompilerlessEnvironmentV1` (RUSTC wrappers cleared for dependency preparation) in the same file is another agent's edit and is unrelated to these failures.

## Resolution of the open item: "controlled resolver child cancellation surfaces the original reason"
- Root cause: not our `withContainedScriptInvocationV1`, not `🪠️linked-signal/`, not `🎛️owned-execution/`. Verified by experiment: with `linkSignalsV1` replaced by `AbortSignal.any` the test still failed, and with the routing file replaced by HEAD plus only the two new exports (`receiveOrOpenScriptProcessInvocationV1`, `withContainedScriptInvocationV1`, without the `sealed` change) it failed identically. The live routing file was restored byte for byte afterwards.
- The cause is the committed design in HEAD `9c8a98ec2349` (759): `ownedStops` in `track` treats a failure that is exactly the abort reason of a caller-owned `additionalSignal` (parent not aborted) as handled, so it never closes the Original. The test's cancelled signal is such an owned signal, so the subprocess correctly exits 0. The test (from 702/707) still declared `/original resolver child cancellation/` as a primary rejection, a stale expectation. The `🛑️owned-cancellation` test ("a nested body rethrowing an owned reason ... leaves the Original live") pins the same design.
- Fix: the test is now a plain isolated test (no declared rejection): the body still asserts `rejects.toBe(reason)`, and the subprocess must pass with exit 0 and no failure. Only edit: `🧪️tests/📥️original-control/🟦️.ts`, `}),/original resolver child cancellation/);` -> `}));`.
- Both guarantees hold and stay pinned by `☣️retry-after-tracked-failure` (contained attempt never closes the process; uncontained primary rejection still ends it with its reason).

## Results
- `original-control`: 13 pass (twice, then 2 more runs together with the other two files).
- `🏃️process/🧪️tests/☣️retry-after-tracked-failure/🟦️.ts`: 3 pass.
- `🌉️mcp/📡️stdio/🚪️gateway/🧪️tests/🟦️.ts`: 68 pass.
- One transient run (3 files in parallel) showed 7 `original dependency update` failures in `original-control`; not reproduced in 3 further runs (probably a concurrent edit by another agent mid-run).
