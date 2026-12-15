# result-adm (lane ADM)

## Done
- Typed-evidence design: schema `CargoAdmissionTempfailEvidenceV1` (native-build/🎟️admission/🧬️schema/🔣️.json), module `🎟️admission/🔁️tempfail/🟦️.ts` (failureLineV1, cargoAdmissionTempfailEvidenceV1, isCargoAdmissionTempfailEvidenceV1, TempfailFactsV1, finishedUnitsV1). The retry names (`isArtifactCompilerTempfailV1`, `retryArtifactCompilerTempfailV1`, `ADMISSION_BOUNDS_V1`) live in the repo library (`📦️artifacts/🏗️native-build/💽️recovery/🟦️.ts`, `🦀️cargo/🗃️unit-cache/🔁️refused-unit/🟦️.ts`); `cargoArtifactBuildFailureLinesV1` is gone (reasons are typed).
- Deleted the old-API test `🎟️admission/🧪️tests/🔁️tempfail/{🟦️.ts,🔣️.json}` (untracked, imported removed exports). Its 3 tests are covered by (repo library `🧪️tests/💽️recovery/`):
  - reasons from data, not text: `structured.test.ts` "only actual typed compiler admission timeout retries" (11 typed rows incl. mixed errors, cancelled, launch failure, schema-validated) + "malformed or unowned evidence never retries" + `🟦️.ts` "the same words in the message of another error never run again".
  - retry once, one report, schema pause: `🟦️.ts` "a typed tempfail build is run again once after the first pause ... reports in both languages"; growing pauses test.
  - real failure / cancellation never rerun: `🟦️.ts` "cancellation during the pause...", "a failing check beside a live signal...", "the default pause ends early on abort...", "an exhausted budget ... a real error after a tempfail is not run again".
  - wasm side: `wasm-build/🧪️tests/🔁️tempfail/🟦️.ts` (2 tests, typed evidence + progress).
- Other importer of removed names: `🧩️component-pass/🔁️tempfail/🟦️.ts` (+ `🧪️tests/{🟦️.ts,🔣️.json}`, untracked, orphan: imported removed `onlyTempfailV1`, `retryOnTempfailLinesV1`, `TempfailRetryPortsV1`, `ADMISSION_BOUNDS_V1` from admission; no importer anywhere). Deleted as superseded by the typed design: `isComponentPassTempfailV1` (code+key+cause) and retry tests in `💽️recovery/🟦️.ts` (component pass tests), `native-build/🧪️tests/component-tempfail.test.ts` (typed evidence from diagnostics; 3 tests), warden-retry `componentPassTempfailOnlyV1`.
- Remaining importers (framework, repo library, ticket scripts classify-report.ts / replay-tempfail.ts) use only names that still exist (failureLineV1 etc.); driver-stages and native-build 🟦️.ts import the repo-library recovery module, which exports them.
- Backup copies of both deleted dirs: 🗑️generated/adm/ (admission-tests-tempfail, component-pass-tempfail).

## Verified by
`test_file` x3 (runs 20261214T111602010Z-16260-jil6op, ...111659189Z-18519-wh1594, ...111737858Z-19654-pfm11g), all exit 0: recovery/🟦️.ts 12/0, recovery/structured.test.ts 4/0, wasm-build tempfail 2/0, native-build component-tempfail.test.ts 3/0. (The pool step reports a first-file "outside the checkout" failure and reruns sequentially; results green.)

## Not done
- The old component-pass cases "long productive pass does not spend the retry budget" and the 11 evidence-shape fixture rows have no one-to-one successor; the budget rule is covered by retryWhenTempfailV1 tests in unit-cache refused-unit and the evidence rule by component-tempfail.json (9 rows). Not run: unit-cache refused-unit test (not touched).
