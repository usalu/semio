READY: SP/H237/stage (repaired by H245; typecheck ~10:16 on the coordinator at load ~30, strict tsc over the three tests and their imports against an overlay carrying the stage: 0 errors; 6 files now, see result-H245.md)

# H237: the four declaration drifts on live

Stage: 3 files, all declarations; every implementation was right, the declarations were stale. No .mjs touched.
- `🏡️resident/🏗️composition/🌐️host/🟨️.d.mts`: declares `CLIENT_BOUND_ENVIRONMENT_V1: readonly string[]` (the .mjs exports `Object.freeze([...strings])`; the `client-kill` test uses it).
- `👁️observation/🟨️.d.mts`: `observationsHold` drops the stray `chunkRows` (impl takes 9; only `observationsHoldWithinRoundV1` has it). Same fix as SP/H164/stage-4 (H196).
- `🌳️closure-graph/🟨️.d.mts`: `sharedTypedTupleV1<Row extends ClosureTypedRowV1>(tuple:Row):Row`, `sharedWitnessV1<Witness>(witness:Witness):Witness` (identity-typed: returns its argument, shares the typed rows), plus exported type `ClosureTypedRowV1=readonly [string,string,unknown]` (same row type as `ObservationWitnessV1.typed`). Both implementations take one parameter.

Rebase order: SP/H164/stage-4 also changes `👁️observation/🟨️.d.mts` (base 66c34ee0..., identical line fix). Land H237 first; H164/stage-4 must then be rebased (its d.mts hunk is already applied). I did not edit it.

## Proof
- Ran here (one bun process, read-only, load ~31): the law's own functions `typecheckAllPairsV1` + `typecheckDriftV1` (the body of the test at 🔬️typecheck/🧪️tests/🟦️.ts:219) over a scratch copy of every .mjs/.d.mts under the two scan roots (220 pairs, > 200 as the test demands; script SP/H237/proof.ts). Without the stage: exactly the four rows of the gate log, no others. With the stage overlaid: `[]`. So these four were ALL the drifts on live now.
- Also ran: tsc (strict) on the shared-witness test against the staged d.mts: the declarations resolve; its only two findings (TS7006 on `copy.flatMap(witness=>...)`, `copy` is `JSON.parse` any) are identical with a plain `any` declaration, so not caused by the stage and not in the staged files.
- Never ran: the whole typecheck test file, the land typecheck (train's gate does it).
- Not mine, but H220's retry will see it: the same log (land-h220a.txt) shows a SECOND failing test, "AMBIENT LAW programs" (line 342, not 219): node `--listFilesOnly` died "JavaScript heap out of memory" at the test's hard-coded `--max-old-space-size=4096` (test line 347) inside the H220 land overlay. H220 reports live baseline 22/1 (only the drift law), so this OOM is overlay or load dependent; I did not reproduce it (heavy on a swap-full coordinator). If the retry shows it, it is H220's overlay program, not a declaration drift.

## Why the land gate let them onto live
Read-only, from git log -S and landings.md. None of the four came through a logged `repo land` landing: landings.md has no entry naming these files in these versions (sha prefixes of the HEAD blobs are absent from it).
- `CLIENT_BOUND_ENVIRONMENT_V1` exported (was a private const): auto-commit 4f7062f9aee (11/28 02:18 snapshot), before the train; host .mjs has changed again since without a logged landing. Never declared in the .d.mts.
- `observationsHold` extra `chunkRows` in the .d.mts: auto-commit 5176def11ec (11/28 21:25 snapshot; observation .mjs unchanged since fa8a184f7cb). Wave 1127 slice-inventory lane era (H21 result mentions chunkRows).
- `sharedTypedTupleV1`/`sharedWitnessV1` exported in closure-graph .mjs: same snapshot 5176def11ec.
Cause: the F65 drift law (wave 1125) is enforced at landing only on the pairs a landing touches (`landCheckedScriptsV1` -> `resolveTypecheckPathsV1` -> `typecheckDriftV1`; a written .mjs pulls its .d.mts and the reverse), and the whole-tree test only runs when the typecheck module itself is touched. These exports/edits were made in place on live by lanes working under locks (the early wave-1127 pattern, "edits in place before the lock"), which no gate sees. Attribution is to snapshot granularity (the commits are auto-commits); I cannot name the lane from the record.

## Gate selection
Does the gate miss the law when a .mjs/.d.mts pair changes? No. The gate's typecheck stage already runs the same drift check on every touched pair (scriptExtensions of the land policy include .mjs and .d.mts; the pair partner is added; result status fails on any drift). So I did NOT add the whole-tree law test to the selection: it would add a ~3 minute test file (the log shows 183 s) to every landing that touches a pair and would block unrelated landings on someone else's in-place drift, while the case it protects (a landing that introduces drift) is already refused by the typecheck gate. The hole is in-place live edits, which only a periodic whole-tree check could see (e.g. `repo typecheck --declarations` in the doctor); not staged here. Read only: I did not run the gate to confirm the refusal path.
