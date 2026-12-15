# Component pass tempfail retry (2026-12-14)

## Cause
The `semio-hub-sourcing-component` pass ended because the unit cache refused two units on capacity (`[admission-tempfail] NOT RUN (capacity, retry later) ...`, exit 75). Cargo printed `error: could not compile` for them. The driver (`runNativeBuildDriverV1`, throw near line 1588) threw a plain `Error` whose text carried the stderr tails, so no retry could recognise it, and the shared tempfail retry did not cover the component pass.

## Fix
- The shared admission retry now has one generic core `retryOnTempfailLinesV1` (new `TempfailRetryPortsV1`); `retryArtifactCompilerTempfailV1` is a thin caller of it, behaviour unchanged.
- New `component-pass/🔁️tempfail/🟦️.ts`: `ComponentPassFailedErrorV1` carries the failure evidence as data (failed components, rustc JSON errors, captured error blocks, stderr tails, non-signal unit exits, host kills, driver failure). `componentPassTempfailLinesV1` accepts a failure only when
  - no compiler error, no kill, no driver failure, every unit exit is 75, and every failed pass has stderr evidence;
  - at least one `[admission-tempfail]` line (which includes the unit-cache `NOT RUN (capacity` line) and no other failure line by the shared `failureLineV1` rule (so `error[...]`, `... due to N previous error` and exit statuses other than 75 reject);
  - every `error: could not compile` unit has its own `(exit status: 75)` line.
  `retryComponentPassTempfailV1` runs the driver again with the shared bounded pauses (5 s doubling to 30 s, budget `queueMilliseconds`), a bilingual progress line per rerun, and cancellation through `check` and `signal`.
- The driver throws `ComponentPassFailedErrorV1` with the evidence (message text unchanged).
- `driver-stages` wraps `runContainedComponentPassV1` in `retryComponentPassTempfailV1` (inside the out-of-space and warden retries, with the control's abort signal). A rerun enters the driver again: finished passes and components come back from the stage cache and finished units from the unit cache, so only the failed pass and its failed units work again.
- Classifier: the real `NOT RUN (capacity` line carries the tag, so `failureLineV1` already returned true; it is now pinned by a new case in the shared `tempfail.json` (also read by the Rust twin, which handles the tag) and by a test. `failureLineV1` itself was not changed so the Rust twin stays identical.

## Files changed
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts`
- `.../🏗️native-build/🧩️component-pass/🔁️tempfail/🟦️.ts` (new)
- `.../🏗️native-build/🧩️component-pass/🟦️.ts` (evidence collected, typed error thrown)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts` (retry wrapped around the pass)
- Tests: `.../🧩️component-pass/🔁️tempfail/🧪️tests/🟦️.ts` and `🔣️.json` (new; 11 cases: pure capacity of the sourcing launch, exit-75 recorded, mixed with a real compiler error, mixed with a real error in the tail, a unit with exit 101, a unit without exit line, kill, driver failure, missing pass evidence, no tag); `.../🎟️admission/🧪️tests/⌛️deadlines/tempfail.json` (+1 case).

## Test results (`repo tools exec --light bun -- test <file>`)
- component-pass tempfail test: 5 pass, 0 fail.
- admission tempfail test: 6 pass, 0 fail.
- `native-build/🧪️tests/diagnostics.test.ts` (tempfail vectors): 4 pass, 0 fail.
- `bun build --no-bundle` of the driver and of driver-stages: exit 0 (syntax only). No typecheck and no cargo build ran.
- `component-pass/🧪️tests/🟦️.ts` and `🛑️cancellation` fail at import before any test: `SEMIO_TEST_ARTIFACT_DIR` is not set in this shell (not related to the change; not run).

## Open
- The repo seals commands on a promoted snapshot; the live tree changes reach `repo` commands only after a promotion, and the sourcing launch must be restarted to pick the fix up.
- Not verified on a live sourcing run.
