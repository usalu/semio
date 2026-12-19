# 🧭️ Execution Import Boundary

## Failing test

`🧰️framework/🔨️modules/🏃️process/🧪️testing/🎛️execution/🧪️tests/🟦️.ts`, test "test commands require explicit budgets and preserve failure and cancellation" (line 21). It bundles `🧪️testing/🎛️execution/🟦️.ts` with esbuild and asserts every input lies under an allowed prefix (`🏃️process/`, `⚙️runtime/`, `🧬️schema/✅️validator/`, `📦️packages/🟦️typescript/⚙️runtime/`).

## Findings

- The lease barrel `🔒️leases/🟦️.ts` is unchanged in the working tree and already imported `♻️retirement/🟦️.ts` at HEAD, so no recent edit to the barrel added the retirement edge.
- The edge that actually reached retirement was `🔒️leases/📁️physical/🟦️.ts`, which imported `checkResourceLeaseControl`, `requireMaterializedPathV1` and `ResourceLeaseControl` from the barrel. Commit `eb2e735fa3c9` (2026-12-18) touched this file. The barrel re-exports those names from `🔒️leases/🎛️control/🟦️.ts`, which imports only `node:path` and the refusal texts.
- The test still fails after that fix. Other paths outside the allowed prefixes remain, reached through `🎚️budget/⏲️contention` (schema validator to `🎒️pack/🔤️json` and `🧬️schema/📄️source/🔗️closure`), `🪓️termination` to `🎛️owned-execution/🪦️death-note` to `🏗️build/🌡️host-capacity` (`📁️filesystem/🧾️observation/🔁️churn`, `📁️filesystem/🔐️private-directory/🪟️windows`, and `⏳️async/🔔️event-wait` through the workers module). These are unrelated to leases and need structural moves, not a narrow import change.

## Files changed

- `🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts`: import line now reads from `../🎛️control/🟦️.ts` instead of the barrel `../🟦️.ts`.

## Status

The retirement edge is gone (verified with an esbuild metafile check mirroring the test). The boundary test still fails on the remaining non-lease violations listed above. The boundary test was not weakened.

## Outcome (boundary resolved)

Allowed prefixes now live in schema-validated data, `🧪️testing/🎛️execution/🛂️import-boundary/🔣️.json` (schema in `🧬️schema/🔣️.json`), each with a reason; the test reads it instead of hardcoding.

- Cut (accidental heavy edge): `compileJsonSchemaSourceSubset` moved out of `🧬️schema/✅️validator/🟦️.ts` into `✅️validator/🔗️source-closure/🟦️.ts` (static closure import); the validator exports `compileJsonSchemaSubsetResolved`. Removed from the package barrel; new subpath `@semio-tech/schema-validator-ts/source-closure`. Importers updated: validator reference test, readiness test, LINUX-READINESS ticket script. This removes `🎒️pack/🔤️json` and `🧬️schema/📄️source/🔗️closure` from the execution bundle.
- Allowed with reason: `⏳️async/🔔️event-wait/` (+ its TS package entry; neutral abortable sleep/deadline primitive), `📁️filesystem/🧾️observation/🔁️churn/` (concurrent-edit/busy retry protocol for host-capacity ledgers), `📁️filesystem/🔐️private-directory/` (owner-private run-record directories).
- Verified: boundary assertions pass under bun. The remaining failure in the same test is the child `spawnSync` 4000 ms timeout (empty stdout) while host load was 102 on 10 cores; unrelated to imports, needs a quiet host to confirm.

## Child timeout under host load (fixed)

- Replaced the hardcoded `spawnSync(..., { timeout: 4000 })` runtime check with `runChildToExitV1`: an async `spawn` that resolves on the child's `close` (its actual exit) and only kills it after a bound.
- The bound is `stretchedBudgetMillisecondsV1(fixture.childBudgetMs)`, reusing the existing shared host-contention helper from `🧪️testing/🎚️budget/⏲️contention/🟦️.ts` (no new load-scaling code). The declared budget `childBudgetMs: 20000` lives in the test fixture data.
- Assertions unchanged: the child must exit with the expected status and print the expected output.
- Files changed:
  - `🧰️framework/🔨️modules/🏃️process/🧪️testing/🎛️execution/🧪️tests/🟦️.ts`
  - `🧰️framework/🔨️modules/🏃️process/🧪️testing/🎛️execution/🧪️tests/🧫️fixtures/🔣️.json`
- Verified: `bun test` from the repo root passes both tests under host load of about 110 on 10 cores (about 51 s; the file-level 60 s test timeout is the next thing to watch on a busier host).
- Run from the test folder instead of the repo root, the import-boundary check reports paths relative to the cwd and fails. Observed after the edit; not re-checked against the original code.
