# 🔎️ Leftover Test Failures

Every failure was re-run with `repo test-file <path>` against the current tree. None of the five was caused by the Bun closure loader, the scheduler, `🌡️host-capacity` or `🔏️revision`, and none of those were touched.

## 1. `🪶️slice-memory` "cold packed bytes per row against the same rows as objects"

- Does not reproduce: 10 pass on three consecutive runs. Measured with `SLICE_MEMORY_REPORT=1`: `objectBytes` 884, `coldBytes` 468, ratio 0.53 against the declared 0.7 (`🔣️.json` `memoRows.maximumColdShareOfObjects`).
- Cause of the earlier failure: not found in code. The measurement is `heapStats()` deltas around a 60 ms settle, so it is sensitive to the process heap state (a concurrent edit of the packed-row store or the interner changes the baseline). The margin today is 0.17, so it is not marginal for the current tree.
- No change made. If it recurs, run with `SLICE_MEMORY_REPORT=1` and compare `objectBytes` first: a low `objectBytes` (string deduplication by JSC) raises the ratio without the packed store getting worse.

## 2. `🎛️phase` (`🏗️build/📥️inputs/💾️storage/🧪️tests/🎛️phase/🟦️.ts`)

- Not a temporal dead zone and not an import cycle. The test extracts the source of `withNxToolingUseV1` with the TypeScript compiler and evaluates it with `new Function(...bindings)`. Module-level constants are not part of the extracted function, so `toolingUseScopesV1` (a module-level `WeakMap` at `⚡️caching/🚀️bootstrap/🛠️tools/📥️use/🟦️.ts:31`) was a free variable: `ReferenceError`.
- Fix (test): the binding table gets `toolingUseScopesV1:new WeakMap()`.
- A second, hidden cause then showed up: all 7 tests of the file failed in cascade, because the first one failed at `expect(body)` with `TypeError: undefined is not an object (evaluating 'observed.usedBytes')`. The writer now reads `ledger.opening`, but the test's `openOriginalGraphLedgerV1` mock only returned `observe()`. Fix (test): the mock returns `opening:{version:1,root,maximumBytes,usedBytes:0,dirty:false}` and `observe()` returns it, the same shape as the real unavailable ledger.
- The first failing `expect` of the writer test now carries the phase and the swallowed error as its message, and the schema check keeps `ajv.errors`, so the next drift names itself.
- Result: 7 pass, 0 fail. The sibling `⚡️caching/🕸️graph/🔏️seal/🎯️selection/🧪️tests/🎛️phase` passes (1 pass).

## 3. Cache reset `⌛️wait` (`📥️opening/♻️reset/🧪️tests/⌛️wait/🟦️.ts`)

- Not the sandbox. `backing-unavailable` is the default `failure` label of `reclaimRepositoryRustImageWithWaitV1`: any throw before the lease phase is reported as that skip. The real error was `requireNativeStorageRootCapabilityV1 is not defined`, printed through `console.error` into the test's `notices`, which the assertion did not show. The implementation calls `requireNativeStorageRootCapabilityV1(...)` at the top of the function, and the test (which extracts the function source) never bound it.
- Fix (test): import and bind the real `requireNativeStorageRootCapabilityV1` (it admits the artifact directory under the test runner, so the guard stays genuine), and the `waiting` assertion now includes `notices` in its message.
- Result: 2 pass, 0 fail. Observation for the implementation owner: a catch-all label that reports an unrelated `ReferenceError` as `backing-unavailable` hides bugs; the diagnostic goes to stderr only.

## 4. `📸️observation/🧪️tests` (`📥️opening/📤️publication/📸️observation/🧪️tests/🟦️.ts`)

- Passes on the current tree: 2 pass, 0 fail. Not reproducible as a failure; the earlier red state is not attributable to the code that is there now (the file was edited by other agents in between). Nothing changed. The nested `🪪️exact-identity` test was not part of the report and was not run.

## 5. `📸️snapshot`: `🧯️fault`, `🧊️frozen/🗂️selection`, `📋️inventory`

- `🧯️fault`: the `/l/.storybook` failure is host state. `SnapshotFaultErrorV1` takes its message languages from `process.env.SEMIO_LANGUAGE` (`en` or `de` gives one language, unset gives both). The test asserted both languages while inheriting the host's `SEMIO_LANGUAGE=en`. Fix (test): construct the error with an explicit empty environment, so the test is hermetic. The German-only assertion already passed an explicit environment.
- `🧊️frozen/🗂️selection` and `📋️inventory`: "0 tests ran" was correct. Every test was `test.skipIf(!SEMIO_TEST_SNAPSHOT_WORKER || ...)`, and nothing in the repository sets `SEMIO_TEST_SNAPSHOT_WORKER` (it is only read, in these two files and in `🧮️digest` and `📜️manifest`). The worker is the `repo` binary built from this tree (`⌨️cli/🧭️repo-cli`, dispatching `--inventory-source-snapshot-v2` and friends); the installed `~/.local/bin/repo` is older and answers `unknown flag: --inventory-source-snapshot-v2`, and no freshly built binary exists under `.cache`. `repo test-file` already refuses a file whose tests all skip ("declares tests but ran none"), so the red result was truthful.
- Fix (tests): the skip is removed. A missing worker, artifact directory or Python is now an explicit thrown error that says so (`this test never skips silently`), so a file that mixes passing and skipped tests can no longer report green with the native check missing.
- Still open (needs a build, not a test edit): the native checks only run once a worker built from the tree is exported as `SEMIO_TEST_SNAPSHOT_WORKER`. `🧮️digest/🧪️tests` and `📜️manifest/🧪️tests` keep the same `skipIf` pattern (4 tests) and can silently skip inside a passing file; they were outside this list and are unchanged.

## Files changed

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/🎛️phase/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧪️tests/⌛️wait/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧯️fault/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧊️frozen/🗂️selection/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📋️inventory/🧪️tests/🟦️.ts`

## Snapshot worker

- Mechanism (the only one in the repo for tree-built binaries, no parallel one): the suite row declares `native` (`variable`, `project`, `target`, `manifest`, `binary`) in `🏗️build/🗂️suites/🔣️.json` (schema `🧪️testing/🗂️suites/🧬️schema/🔣️.json`, `Native`). `runProcessTestSuiteV1` (the one function under both the suite runner `📜️script.ts` and `repo test-file`) builds, for each file that names the variable, the declared Rust target through `runDeclaredRustBuildV1` (a cache hit once built), holds its published executable through `withRepositoryPublishedCargoExecutableV1` for the whole run and puts the path into the test environment. The binder is `🏗️build/🗂️suites/🦀️native/🟦️.ts`. A suite that declares a binary without a binder throws `script.suite-native-missing`; files that name a variable never go to a remote machine.
- Declared for `build-source-closure` (owns all snapshot files): `SEMIO_TEST_SNAPSHOT_WORKER` = `@semio-tech/repo-cli-rs:build-cli`, binary `repo`, `preparationMs` 1800000 so the build is funded apart from the 300 s test budget. The project target `test-build-source-closure` (`⚡️caching/📋️project.json`) now `dependsOn` `@semio-tech/repo-cli-rs:build-cli`; `repo test-file` adds the nested launch to the build caller grant (`processTestSuiteNativeLaunchesV1`).
- `🧮️digest` and `📜️manifest`: `skipIf` replaced by a `worker()` that throws when the variable is missing; no silent skip remains in the snapshot tests.
- Verification status: NOT green yet. All four files route correctly and the nested `build-cli` build starts through the graph (waits on the graph service of up to several minutes were waited out, nothing was killed). Every run then fails inside `build:neutral-child` with an unrelated, concurrent workspace fault: "The lock file of dependency scope ♻️mit-bestand is out of date ... 🎤️präsentation/📅️33.projektetage/📦️packages/🟦️typescript, 📋️bericht/📦️packages/🟦️typescript, 🧺️demonstrator are listed by the lock but are no member". Regenerating that lock belongs to its owner and was not done here. Rerun the four files with `repo test-file` once the lock is regenerated.
- Not done: no law yet pins `native` against the target `dependsOn`; the process suites tests and the texts law were not run after the schema and catalog additions.

### Files changed (snapshot worker)

- `🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🧬️schema/🔣️.json`, `🟦️.ts`, `🏃️run/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📖️texts/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🗂️suites/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗂️suites/🔣️.json`, `📜️script.ts`, `🦀️native/🟦️.ts` (new)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📋️project.json`
- snapshot tests `🧮️digest`, `📜️manifest`
