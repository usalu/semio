# H245: repair of SP/H237/stage after the 10:03 typecheck refusal

Stage: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H237/stage (now 6 files, bases = live, verified by sha256 at the end). Added: the three test files. Live untouched.

## Cause and change per error
- request-owner (56,4) TS2322: `createSlicePoolV1` declares `createWorker(url,data,environment:Readonly<Record<string,string|undefined>>)`; the test's stub typed `environment:Record<string,string>` (contravariant parameter). The declaration is right (the pool passes a process environment with undefined values). Test: parameter typed `Readonly<Record<string,string|undefined>>`.
- request-owner (43,100) TS2769: `sliceWorkerEnvironmentV1` returns `Record<string,string|undefined>`, so `expect(environment[name]).toBe(value)` needs `value` string|undefined, but `Object.entries(row.base)` over the untyped JSON row gave `unknown`. Test: `Object.entries(row.base as Record<string,string>)`. (Not CLIENT_BOUND_ENVIRONMENT_V1; that declaration is unchanged and correct.)
- shared-witness (11,38) and (11,65) TS7006: not a generics problem. `copy` is the result of `JSON.parse` (any), so the callbacks of `copy.flatMap` have no contextual type, whatever `sharedWitnessV1` declares. Test: `copy:typeof stored=JSON.parse(...)`. Declarations kept as H237 had them (identity generics); the other uses (`as typeof witness`, `as {typed:unknown[]}`) infer fine.
- discovery-round (12,35), (13,31) TS2339: taken verbatim from SP/H164/stage-4 (H196): the `as never` cast on the argument of `observedTypeScriptHost<T>` removed so T is inferred from the spread `ts.sys`.

SP/H164/stage-4 must be rebased after this lands: its discovery-round test (base 3c92d902...) and its observation .d.mts hunk are both in this stage now; only the .mjs and birth test remain its own.

## Proof
- Harness: overlay (symlinked checkout with a copy of the build dir plus the stage tree; /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H245/ov.py), tsc strict via the library tsconfig (as the typecheck policy), the three tests only (imports followed).
  - Without the repair (stage of 3 .d.mts): exactly the 6 errors of the gate log, same lines and codes (harness is faithful).
  - With the repair: no output, 0 errors (tsc 2:17 at load ~30).
- Drift law pair check (H237's proof.ts over the stage): 220 pairs, `[]` (0 drifts).
- Tests: runtime of the three edited tests is byte-identical to live after stripping types (Bun.Transpiler, /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H245/strip.ts: IDENTICAL x3), since all edits are type-only. shared-witness ran in the overlay: 2 pass 0 fail. request-owner and discovery-round could not run in an overlay (source-revision capture refuses a checkout outside the repo: "Reducing finite Source revision request required"); not run on live (no live edits allowed); their live results are the gate's (H164 previously: tests passed).
- Not run: the land typecheck function itself (the train's gate does it).
