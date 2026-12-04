ready to land: /Users/ueli/semio-wave-sp/1203/TC1b/stage (supersedes TC1; refused 20:45: the land gate runs the live typecheck implementation and policy, so the ambient fix cannot act on its own land)

# TC1 - Whole-Tree Type Errors: Inventory, Root Cause, Fix (wave 1203/12)

## Counts
- Live whole-tree `tsc` (library project, all `**/*.ts`): 133 errors in 64 files before.
- Live + TC1 stage overlay: 57 errors after. Of these, 4 sit in the files K1d owns (left out on purpose), 9 in files whose live version moved under my edits (schedule/source 6, preflight 3; dropped from the stage), and 3 are new live churn since the baseline (lane-in-use 2, global-prepare 1). The rest is in-flight work of other lanes (see Deferred). Four further stage files were dropped after the run because live moved under them (jobs test, fleet-fetch install test, shared-witness test, stale.test); live's own versions of two of them already cover the fix.
- The 0-error target is not reachable inside a minimal stage.

## Before inventory (live, 133)
By code: TS2345 29, TS2322 24, TS2339 19, TS7006 19, TS18046 8, TS2352 6, TS7053 4, TS2783 3, TS2558 3, TS2769 3, TS2741 3, TS2353 2, TS2554 2, TS2722 2, TS2724 1, TS2416 1, TS18048 1, TS1354 1, TS2367 1, TS2344 1.
Biggest files: custody `cut` tests 15, `service-end` tests 9, `windows` tests 5, `lazy` tests 5, `schedule/source` 5, `retention` tests 4; 58 more files with 1 to 3 each.
Patterns: (1) strict `toBe/toEqual` matchers in programs of few files (the refusals of U6, C1, LR1tc2); (2) test fixtures and callbacks drifted from changed signatures (TS7006/TS2345/TS2322); (3) hand-written `.d.mts` of `.mjs` modules lagging their sources (TS2339/TS2554/TS2724/TS2416); (4) `unknown` narrowing in tests (TS18046/TS2352).

## Root cause
`bun-test-matchers.d.ts` augments `bun:test` `Matchers<T>` with lax `toBe/toEqual/toStrictEqual`. Only a whole-project program (`include **/*.ts`) reaches it. `repo typecheck` and the land gate build a per-selection tsconfig with `include:[]` and `files:[touched+importers]`, so the augmentation was absent and bun-types 1.4.3's strict `toBe(expected:T)` overloads applied: the same file passed whole-tree and failed in the gate (TS2769/TS2345).

## Fix (one place)
- `typecheck/🔣️.json`: policy `ambient` entry `bun-test-matchers` (project `library`).
- `typecheck/🟦️.ts` `typecheckConfigurationV1`: puts the ambient declarations of the project first in `files`.
- `typecheck/🧪️tests/🟦️.ts`: new test that loads the real compiler (`getParsedCommandLineOfConfigFile`) and asserts the configuration holds the ambient declarations of its project and of no other; the existing AMBIENT LAW test accepts a root-relative path. Typecheck test file: 42 pass, 0 fail.

## Per-file fixes (stage: 40 edited files + 2 new `.d.mts`)
`.d.mts`: service-end and status created; service host, slice-pool, format-stamps, plan updated. Sources: headroom, successor, birth, host-capacity decision. About 30 test files fixed (callbacks typed, fixtures re-shaped, narrowing).

## Deferred (not in stage)
- Owned by K1d: host-capacity decision tests TS2783 (3), component-pass SEMIO_OFFLOAD TS2339 (1).
- Live lane work in flight: schedule/source, snapshot, preflight and its worker (live moved), cut tests (15), hook-bound (2), windows (5), retention (4), headroom-growth/ledger (5), pause/identity (3), terminal (2), remote-operation cad-budget (1), manifest app-definition (1), command test (1).

## TC1b (after the TC1 refusal at 20:45)
- Gate path: `landTypecheckV1` -> `runTypecheckV1` with `landTypecheckPolicyV1` reads the live policy JSON and live `typecheckConfigurationV1`, so the ambient fix only takes effect after it lands. TC1b keeps the fix and also types the 10 strict-matcher sites directly (`expect<unknown>(...)`, no casts; cad-budget `??0`).
- Proof: live `landTypecheckV1` on the TC1b overlay: passed, 57 files (22 importers).
- Left untouched on purpose: drift test (skips without native compiler; a touched skipped file is a never-excused red), host-capacity decision files (K1d), publication.test.ts (K1e), entry-child.test.ts (red on live too: hardcoded ticket directory missing; cause of the child hello failure not found).
- Compiler test: typed narrowing plus one always-running fixture-row test, so the touched file no longer reports 0 pass.
- Tests in overlay: 77 pass; hub test 'neutral registry' fails only for the missing SEMIO_TEST_ARTIFACT_DIR env of a bare bun run.
