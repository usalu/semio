ready to land: FX5a, FX5b, FX5c (queued, precheck OK; FX5c after FO1b). The typecheck/test reds of the gate that are fixable in this lane end; three more end by landing queued TC1i, and one needs a design call (see "Left").

# FX5 - Remove the live reds every gate reports as "on the live tree too"

Method: reproduced on live with a stage-restricted `tsc` (config in the scratchpad, `files` only, root `typeRoots`; `bun-test-matchers.d.ts` added only where noted) and direct bun (`--timeout 120000`, `SEMIO_TEST_PYTHON_BINARY`). Proof in one `cp -cR` overlay (`1204/FX5/ov`, nice 15, transpiler cache off), deleted afterwards. No live file was touched.

## Root causes
| Red | Cause | Kind | Fix |
|---|---|---|---|
| `graph/discovery` (84,34) TS2540 | `primary.length=0` on the read-only result of `withClosurePassV1` | code (type) | FX5b: `const primary=[...await ...]`, the copy is cleared as before |
| `vitest` on `ImportMeta` (RS40) | in-source `import.meta.vitest` block in `🖼️assets/.../📽️projection` plus a test file that only exported `registerTests1(vitest)`; bun never defines `import.meta.vitest`, so the test never ran | stale test | FX5b: block removed, test is a real `bun:test` file |
| missing storybook file (RS40) | a clone holding only `🧰️framework` lacks the repo-root `.storybook`, which `📖️storybook/🧰️preparation/🕸️engines` imports | proof-environment only, not a live red | none (the full land overlay has it); the root `tsconfig.json` include `js/compose/.storybook/**` names a directory that no longer exists, left alone (root file) |
| target-platform TS2345/TS2322 (3) | `rows.find(...)` row type has `pinned?: string` | stale test (types) | FX5b: type predicate narrows `pinned` and `refused` |
| scheduler TS2769 (2), test-file remote TS2769 (1), compiler tests TS2769 (2), plus commit-guard and history-profile rows of `live-typecheck.json` | the gate's per-selection program (`include:[]`, `files:`) lacks `bun-test-matchers.d.ts`, so bun-types' strict `toBe` applies (TC1 root cause) | gate config | already staged in queued **TC1i** (ambient policy + compiler test narrowing). Proved: adding the ambient file to the same program removes all of them on live. Not duplicated. |
| DECLARATION DRIFT LAW (52 rows) | hand-written `.d.mts` lag their `.mjs` | stale declarations; one script fault | FX5a: coordinates (40 constants/functions), reap `listProcessesV1` arity, failure `registryChangedOfV1`, plan `lostCauseV1`, messages `withheldFieldsV1`, assembly two undeclared exports; assembly `.mjs` had ` export function assembleGenerationStreamV1` indented by one space (the column-0 scanner saw a phantom declaration): indentation fixed. The remaining 5 rows (host x3, observation x1, format-stamps arity) are exactly what queued **TC1i** declares. |
| pressure-relief "projected write" | stale test: the store asks `blobBoundBytes(upload)` for a demand-aware bound since the upload-demand change; the test's constant `2**30` ignores the demand, so nothing is ever evicted | stale test | FX5c: the test builds its bound with `remoteCacheBoundV1` over the partition facts and `remoteCachePressureBytesV1` |
| pressure-relief "concurrent refusals" | code fault + stale stub: a second refusal inside the 5 s pause returned without folding its bytes, so a larger concurrent refusal never reached the collection and its retry met a relief sized for the smaller one; the stub also read the old numeric second argument | code | FX5c: `relieve` folds the demand into the queued collection while a relief is running (still no storm: `collect` keeps one queued run); stub reads `upload.reserveBytes` |

## Red before / green after (overlay)
- tsc on the live files: 5 reds in the 4 named test files + discovery -> after FX5b + TC1i ambient: 0 in them (only the clone-only storybook import remains).
- target-platform / scheduler / remote / compiler tests: matcher rows gone with ambient (TC1i); target-platform 3 -> 0 (FX5b).
- typecheck tests, DECLARATION DRIFT LAW: 52 rows -> 5 with FX5a alone -> 0 with FX5a + the three TC1i `.d.mts` merged (law 1 pass).
- icon codegen test: 0 tests ran -> 1 pass.
- pressure-relief: 3 pass 2 fail -> 6 pass 0 fail (FO1b alone with the new test: 5 pass 1 fail, the concurrent test, proving the store change is needed). All 10 store test files green (31 tests).
- 49 TS importers of the changed `.d.mts` type-check: none of the 19 errors names a changed export (they are TS7016/TS7006 of other missing declarations and the storybook clone gap).

## Left (not fixed here)
- `live-reds.json` also lists suite laws (process module/caching suites, platforms), `rust-change`, `shared-writer`, `failure-tail` etc.: other lanes' territory, not named in this brief.
- Finding for a design call: with a demand-aware bound, a claimed (in-flight) entry survives the collection plan but its blob falls above the pin ceiling, is unpinned and can be freed by the host guard. The third pressure-relief test ("a claimed entry stays protected") keeps its constant bound, so it does not catch this. Worth a follow-up lane (pin plan should count protected rows).
- The root `tsconfig.json` include of `js/compose/.storybook/**` is dead (no `js/` dir).

## Stages
- FX5a (7 files, no after): `d.mts` x6 + assembly `.mjs`.
- FX5b (4 files, no after): discovery, target-platform test, icon projection, icon codegen test.
- FX5c (2 files, after FO1b: stacks on its store and pressure-relief tree files).
