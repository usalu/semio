# test-file builtin-read refusal (2026-12-08)

## Reproduction
`repo test-file <host-capacity head-yield test>` failed before running with `Closed compiler builtin-read import coverage refused: 🔬️test-file/🧪️vitest/🟦️.ts has 2 built-in imports and the rewrite identified 3 [mode=esm]`. It is raised by `redirectCapturedBuiltinReadsV1` (`🏗️build/📥️source/🔏️closure/🍞️bun/🟦️.ts`), not by the vitest module itself, which is only the refused source.

## Root cause
The sealed snapshot `ee07f8d2316c` (promoted 13:04:29) held a peer's temporary probe in `🔬️test-file/🧪️vitest/🟦️.ts`, `readTestFileVitestOwnersV1`: `require("node:fs").appendFileSync("/private/tmp/.../dbg.txt", ...)`. Bun's TS transform adds `var {require}=import.meta` to ESM, so the parser counts one `node:fs` read less than the rewriter finds. The gate refuses, correctly. Same cause as the 2026-11-22 incident (PROCEDURAL-3D-END-TO-END). The snapshot copy was extracted and checked with the real function (`builtin-read-probe.ts`, `snap-extract.ts`): the snapshot file is refused, the live file and the staged file are accepted.

The probe was already gone from the live tree (file mtime 13:10, after the seal), so no code fix was needed. The gate is unchanged. A later promotion by a peer sealed the clean file, and the reproduction then ran.

## Change
Regression test in `🏗️build/📥️source/🔏️closure/🧪️tests/📥️stream/🟦️.ts`: a transpiled ESM module with `require("node:fs")` is refused with the owner and mode named, while the import form is redirected. It passes (`bun test -t`, 3 related tests pass).

## Results
- head-yield: 4 pass, 0 fail.
- warden `victims-and-backpressure/🟦️.test.ts`: 10 pass, 0 fail.
- `foreign-accounting/🟦️.ts`: 3 pass, 0 fail.
- Full `stream/🟦️.ts` suite through `repo test-file`: 22 pass, 3 fail, all unrelated to the new test. Two failures are a "Closed authorizer relative source path required" error from a test-sandbox path, and one is `Unexpected finally`, a syntax error in some library file on the live tree at that moment. Not investigated further.

## Open
- No promotion is needed for the refusal; the current seal already runs the tests. My new test is in the live tree only until the next promotion.
- A peer's debug is still in `🔬️test-file/🧪️vitest/🟦️.ts` (the ` DBG file=` suffix in the `vitest.config-invalid` reason). It does not trip the gate, but it should be removed.
