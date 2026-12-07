# CAD TypeScript re-verification (2026-12-06)

## Scope
- Plugin: `✏️s/🔌️plugins/📐️cad` (engine, kernel, interactions, extensions).
- Dev CAD: `✏️s/🧑‍💻dev/📐️cad`.
- Candidate list: 43 `.ts`/`.tsx` files with a test-runner marker (`reverify-candidates.txt` in `🗑️generated`, built by the same rule as `build-cad-test-list.sh`, extended to the dev tree).
- Runner: `repo test-file -- <batch>` via `reverify-cad-test-files.sh` (batches of 10, logs `rv-batch-N.log`, exit `rv-batch-N.exit`). Retries on exit 3 and on "not run, waited" capacity refusals; batch 2 needed two capacity retries before it ran.
- No source file was edited.

## Totals (from each batch's summary line)

| Batch | Candidates | Passed | Failed | Not run (no runner, refused) | Exit |
|---|---|---|---|---|---|
| 0 | 10 | 8 | 0 | 2 | 2 |
| 1 | 10 | 6 | 0 | 4 | 2 |
| 2 | 10 | 9 | 0 | 1 | 2 |
| 3 | 10 | 5 | 2 | 3 | 1 |
| 4 | 3 | 1 | 1 | 1 | 1 |
| **Total** | **43** | **29** | **3** | **11** | |

Exit 2 means refusals only. The refusals are helper modules with no runner of their own (`runner.undeclared`), which `test-file-routing.md` says to run through their owner.

## Failing files

1. `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔬️layering/🟦️.ts` (vitest, 2 of 2 tests failed)
   - `spatial and CAD ownership > answers removable command vectors and restores independent owners`: `Error: Cannot find module '.../✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️packages/🦀️rust/🕸️bindings/semio_session.js'`. The Rust bindings are not built in this checkout.
   - `spatial and CAD ownership > resolves the CAD package with every artifact and oracle hidden`: `Build failed with 1 error: ... 🌊️session/🟦️.ts:27:32: ERROR: Could not resolve "./📦️packages/🦀️rust/🕸️bindings/semio_session.js"`. Same missing bindings.

2. `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/🧠️semio/🟦️.ts` (vitest, 9 of 9 tests failed)
   - `createBoxFromCorners volume matches axis-aligned footprint×height`, `createBoxFromCornersDiff includes one face bucket ...`, `solid.sphere command creates a solid with the expected volume`, `solid.booleanDifference cuts a sphere out of a box`, `energy wall command uses its independent extension contribution`, `the semio brep kernel answers every affine-transform vector ...`, `a retained session closes in time slices ...`, `every brep_invoke call the kernel makes is a declared verb ...`, `linear prism vectors match the independent OpenCascade kernel`.
   - First errors: `Cannot find module '.../🌊️session/📦️packages/🦀️rust/🕸️bindings/semio_session.js'` (`ERR_MODULE_NOT_FOUND`, same missing bindings), plus two fixture reads that fail with `ENOENT`: `.../🧱️linear-prism/🔣️.json` (resolved under the plugin path) and `.../🌊️session/🔣️.json`.

3. `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🧭️vitest-routing/🟦️.ts` (bun, 1 of 3 tests failed)
   - `cad-js vitest suites are owned by the declared vitest config`: the owner entry for `🔬️layering/🟦️.ts` has an extra key `"environment": "node"` (`Expected - 0`, `Received + 1`). Assertion at `🧭️vitest-routing/🟦️.ts:16`.

## Typecheck

## Fixes (2026-12-06)

- `🧭️vitest-routing/🟦️.ts`: the framework owner type (`TestFileVitestOwnerV1` in `🔬️test-file/🧪️vitest/🟦️.ts`) already carries `environment` (`node` or `dom`, read from the owning config), so the owner config was right and the test expectation was stale. The test now derives the expected `environment` independently from the declared config's `test.environment`. Passes (3 of 3).
- `🔮️spatial-kernel/🧠️semio/🧪️tests/.../🟦️.ts`: three relative URLs climbed seven levels from the dev file (above the checkout) instead of five (to `✏️s`); they now resolve the `linear-prism` fixture, the `🌊️session` brep-invoke catalogue and schema, and the session sources. Both ENOENT reads are gone. Passes with the bindings present.
- `🔬️layering/🟦️.ts`: passes once `semio_session.js` exists; no test change.
- Bindings: the `@semio-tech/cad-js:test` target already declares `dependsOn @semio-tech/s-spatial-kernel-semio-session-rs:wasm`, but `repo test-file` runs vitest directly (`runVitestFileV1`) and never executes `dependsOn`, so the bindings come only from a prior wasm build in the live tree (the snapshot copies them).
- Open framework gap: running `repo run <dep>` from inside `runVitestFileV1` was tried and reverted; the nested repo in the snapshot lane fails with `Invalid resource lease database ... (symbolic link ...)`. The right fix is to run `dependsOn` before the snapshot is captured in the caller door, which needs the lane lease-database symlink and door ordering to be owned by the build-infra owner.
- Result: `repo test-file` of the three files, 3 passed, 0 failed (bindings present from the concurrent Rust agent's wasm build; a `repo run ...session-rs:wasm` re-check stayed queued on host capacity).
