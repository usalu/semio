# test-rust: scheduled work without a capacity grant

## Cause

`runScheduledInvocationV1` (`build/🧭️invocation/🗓️schedule/🟦️.ts`) sets `SEMIO_SCHEDULED_JOB` on the environment object of the request while the work runs. `repo test-rust` passes its `child` environment as that object and spawns `repo cargo ... test` from the work. The child therefore carries the job token but no `SEMIO_HOST_CAPACITY_GRANT`, and the native gate `tool_admission` (`host-capacity/⌨️command/🏃️run/🦀️.rs`) denies with `inheritWithoutGrant`.

The other scheduled commands each acquire a grant inside their own work: `repo cargo` (`withBuildCapacityV1`), `test-file` (`createTestFileCapacityV1`, retained reservation), `typecheck` (`withTypecheckCompilerCapacityV1`), `run` (`admitPlannedTaskExecutionV1`). test-rust was the only caller of `runScheduledInvocationV1` that spawned a Repo child with no grant. The scheduler admits a job by its estimate but never held host memory itself.

## Second bug: the refusal was silent

The work saw no test line, judged the part `split`, threw the `notRun` error, and the catch block suppressed that message because `ownVerdict` was already set. The output showed only `test-rust: <path> split`. The reproduction exits 1 here, not 0; the Rust fast path (`--no-merge`, `merged.rs`) is not involved. Two further holes closed: a scheduler outcome `ok` that never ran the work (or a part that did not pass) could end with exit 0, and a refused child was indistinguishable from a missing test.

## Fix

- `withScheduledGrantV1` and the option `grant:true` of `runScheduledInvocationV1`: the scheduler holds a retained capacity grant sized by the job estimate (`limitMegabytes`, `withRootCommandCapacityV1`) and exposes `SEMIO_HOST_CAPACITY_GRANT` and `SEMIO_HOST_CAPACITY_PLAN` in the same environment as the job token, restored when the work ends. Every Repo child of the work borrows it.
- test-rust passes `grant:true`.
- test-rust fails with exit 1 when a selection ran no test: the child exit code is checked, a refused child prints `childRefused`, a missing test prints `notRun`, both in English and German (policy and schema extended). The error message is always printed; a part that did not pass shows `failed`. Exit 0 requires an own verdict `ok` (or a shared run that answered `ok`).

## Audit of the other callers

`repo cargo`, `test-file`, `typecheck`, `run` hold their own grant inside the work, so they stay as they are (a second grant would double-book). Any new caller that spawns Repo children from scheduled work sets `grant:true`.

## Needs the native binary

`test-rust/⌨️command/merged.rs` (not referenced by the current module tree) sets `SEMIO_SCHEDULED_JOB` on its child with no grant too. It would need the same grant in Rust. The edited policy JSON also differs from the copy compiled into the installed binary, so the native `--no-merge` fast path declines and falls back to the TypeScript path until the binary is rebuilt (not done here by rule).

## Tests

- `build/🧭️invocation/🗓️schedule/🧪️tests/🎫️grant/` (JSON vector plus bun test, real scheduler store and capacity ledger): granted work sees a live grant row beside the job token, ungranted work sees none; both are removed afterwards.
- `build/🦀️test-rust/🧪️tests/🟦️.ts`: the request carries `grant`; a refused child, a missing test and a scheduler that never ran the work all exit 1 with both language messages.
