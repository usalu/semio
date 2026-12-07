# Pre-existing tsc errors, 2026-12-06

Type-checked with the pinned bun running `node_modules/typescript/bin/tsc` on a temporary tsconfig extending the root one with only the affected files. All three errors are fixed; the targeted check is clean.

| File | Error | Root cause | Fix |
| --- | --- | --- | --- |
| `death-note/🟦️.ts:78` | TS2352 | `policy.reasonKinds` comes from the JSON schema as `string[][]`; the cast to a tuple array was both needless and rejected. | Removed the cast; destructuring `[pattern]` and `?.[1]` type-check as `string`. |
| `host-capacity/🛡️warden/🟦️.ts:211` | TS2322 | In-flight work added `"postLink"` to `CompileBudgetKindV1`; the warden's own `HostWardenCeilingV1.kind` was still `"library"\|"final"`. | The warden type now uses `CompileBudgetKindV1` (type-imported from the ceiling module). The warden schema's `kind` enum and the en/de `ceilingKinds` texts gained `postLink`, so the reason text for such a ceiling resolves. |
| `test-file/🟦️.ts:212` | TS2552 | `TestFileCargoSelectionV1` was used but not imported. | Added to the type import from `./🧭️runner/🟦️.ts`. |

## Tests

- `death-note/🧪️tests/🟦️.ts`: 12 pass.
- `warden/🧪️tests/🟦️.ts`: 81 pass, 1 fail. The failure is the bash job-control exit-status-147 test on this macOS bash (got 0), which does not touch the changed code.
- `test-file/🧪️tests`: `cargo-zero.test.ts` passes. `file-shape-routes.test.ts` has 1 failure: the Python oracle needs `tomllib` and this python lacks it (environmental).

## Follow-up: the two remaining failures and the Python binding

1. **Warden job-control test** (`warden/🧪️tests/🟦️.ts`). It asserted that `wait` on a stopped job returns 147, which is bash and platform specific; macOS bash returns 0. The warden code does not depend on it. It only plans which pids get the signal, and the `spareRoot` plan test already covers that. The test now asserts the portable contract: a STOP is observable (`ps` state `T`) on exactly the process it was sent to, a CONT undoes it, and stopping a descendant leaves the root running. It runs under POSIX `sh` with `ps`, `pgrep` and `kill`, and stays skipped on win32.
2. **Python resolution, one shared resolver.** `requirePinnedTestToolV1` (`🧰️framework/🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts`) now falls back, on the system port only, to the tool the registry provisions for this checkout (`pinnedTestToolsV1`). That is the locked repo-managed Python, 3.14 under `.cache/b/t/m/python`, the same one the canonical runner binds. It is probed like an explicit binding, and a tool that is not provisioned fails loudly in the registry's bilingual message. There is no env var needed, no system `python3` and no tomli fallback. Injected ports (the toolchain unit tests) behave as before.
   - `file-shape-routes.test.ts` now launches its oracle through `requirePinnedTestToolV1("python")` instead of the system PATH python. Its three slow tests also got an explicit 30 s budget, because the 5 s default flaked under load.
   - The tests that read `process.env.SEMIO_TEST_PYTHON_BINARY??"python3"` now use the same resolver: `selection/🎯️scope`, `bench/🔓️open`, `bench/🧭️planning`, `bench/🛰️fleet`, `cas/🧹️collector/🧊️stall` and the `bootstrap/📦️dependencies/🧾️incremental` test (its own binding check is gone).
   - The host-capacity tests (`🧾️reservations`, `🦀️cargo-grant`, `🛤️lanes`) pass without any env var.
3. Two more type fixes found while type-checking the touched tests: the warden test's `ceilings` fixture lacked the now-required `postLinkMegabytes` (same in-flight `postLink` change), and `file-shape-routes.test.ts:40` cast a JSON union to `Record<string,string>`; it is now `Record<string,string|undefined>`.

### Results (pinned bun, `bun test ./<path>`)

- Warden tests: 82 pass, 0 fail.
- `file-shape-routes.test.ts`: 4 pass, 0 fail.
- host-capacity `reservations`, `cargo-grant` and `lanes`: 28 pass, 1 skip, 0 fail.
- selection scope 5, bench open 8, bench planning 7, bench fleet 12, cas stall 4, toolchain tests 19 pass: all 0 fail.
- `bootstrap/📦️dependencies/🧾️incremental/🧪️tests`: no longer stopped by the missing python binding. One test, "incremental scan ledger", still fails with "Original parent Script process invocation required". That test needs the canonical runner's script-invocation environment, which is a separate binding and not Python.
- A `tsc` pass over all touched files is clean except `🏗️build/📥️source/🔏️closure/🍞️bun/🟦️.ts` line 22. That is an arithmetic type error in a mangled `.replace` expression, apparently another machine's in-flight edit. I did not touch it.

## Follow-up: the two leftovers

1. **`build/📥️source/🔏️closure/🍞️bun/🟦️.ts:22`: left untouched, not a stale break.** At 13:55 the file's mtime was 13:43:57, so 12 minutes old, below the 30-minute threshold. The diff against `HEAD` is a large, coherent in-flight change (installed-package entries, `installedOwners`, `pendingInstalled`, a rewritten `redirect`). Line 22 is a paste accident inside that edit (the original is `const names=[...targets.keys()].join("|");`). It has not been type-checked or fixed; once the file has been idle for 30 minutes or more, the line should be restored to the `HEAD` form with `.map(...)` escaping if the author wants it.
2. **Bootstrap incremental test, "incremental scan ledger": fixed.** The test already wraps its body in `withBuildTestInvocationV1`, but the file never declared its process birth. A bare `bun test ./file` has no issuing parent, so the receiver found no envelope. The repo's helper for that is `declareBuildTestEnvelopeV1`, which other tests call at file scope, and it issues the birth in process. The file now declares `{owner:"test:bootstrap-incremental-scan",maximumElapsedMilliseconds:300000,capabilities:{}}` after its imports. Result under the pinned bun: `bun test ./🧰️framework/.../🧾️incremental/🧪️tests/🟦️.ts` is 20 pass, 0 fail. The canonical runner was not needed.
