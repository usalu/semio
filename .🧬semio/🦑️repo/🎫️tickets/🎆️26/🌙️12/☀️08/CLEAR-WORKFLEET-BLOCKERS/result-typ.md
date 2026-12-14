# Result TYP: product type error in build/🌐️remote-execution

## Done
- Found the one product type error that `repo doctor` reports for area build/🌐️remote-execution: `🚀️offload/🎟️token/🟦️.ts(18,64)`, `Property 'tokenWaitMilliseconds' does not exist on type ...`.
- Cause: commit 3093924cda3 removed `tokenWaitMilliseconds` from the offload schema (`🚀️offload/🧬️schema/🔣️.json`, limits and value 30000) on purpose, but the token module still used it as the default of `reacquire`.
- Fix: `reacquire(maximumMilliseconds:number)` now takes the wait explicitly (no default to a removed key), and the now unused `OFFLOAD_POLICY_V1` import is removed. No caller existed inside the repo, so no call site changed. No `any`, no cast, no comments.

## Verified by
- `SEMIO_LANGUAGE=en repo typecheck <offload/🎟️token folder>`: `typecheck: passed, 1 files (0 importers)`, 0 errors in the token file.
- Before the fix, `repo typecheck` on the whole remote-execution folder showed 12 errors in 467 files. 11 of them are in test files and are not product code. The doctor count of 1 product error is the token-file error above.

## Not done
- The 11 test-file errors in remote-execution (for example `🟦️.test.ts` in status/cancellation, `beyond-host/🧪️tests`, `gate/🧪️tests`, `refusal-reason`, `host-capacity`, `snapshot`, `fleet-status`) are out of scope of this lane, which targets the one product error.
- No `repo test-file` run: no test file covers `releaseImplicitTokenV1` (`🧪️tests/🎟️token-retention` covers other code).
- `repo typecheck --declarations` reports an unrelated declaration drift (`backgroundGrantWorkersV1` in `📦️project-nodes/🏊️project-farm/🏊️pool/🟨️.d.mts`); not touched.
