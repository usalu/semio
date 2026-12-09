# Result resident-g (wave 1208a): causes 3, 4, 7

## Cause 7: `repositoryCommandReadsGraphV1 is not a function` (6 workers)
- Root cause: `⌨️command/⚙️runtime/🟦️.ts` imported `../../🧭️selection/🟦️.ts` (build-level selection module, no such export) instead of `../🧭️selection/🟦️.ts` (command selection). Already corrected in the live tree (runtime file rewritten Dec 8 05:57); the evidence logs are all older (newest 03:17, captured sealed snapshot 12-07).
- Added guard: `🏗️build/⌨️command/⚙️runtime/🧪️tests/🟦️.ts` scans the runtime for every inline `(await import("…")).name` and proves the resolved module exports that name (15 pass). It would have caught the wrong specifier.
- Note: the sealed implementation on workers predates the fix (seal promoted 03:49); workers need a promotion/landing to pick it up.

## Cause 4: `BUILD_OWNER_FAILED` (13 workers)
- Stale. Newest is 12-08 03:17 (m17); all others 12-04..12-06. Root cause was `failed build.observation.field-absent /package/metadata/semio/cargo-execution` for `framework-rs`, `norm-din4108-rs`, `ui-contract-rs`, `ui-rs` (Rust packages without a Cargo execution declaration were refused). Fixed at 03:14 in `🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs` (absent field = no Cargo execution, missing manifest still refuses), with test `🧪️tests/cargo-execution-absent.test.ts`. Re-ran it: pass.

## Cause 3: "resident slice worker exited with code 1" (11 workers)
- Most evidence is stale: the 12-07 21:36 failures (`schema.$defs.Retention.const` undefined in `🕸️graph/📥️load/💾️owner-checkpoint`) are gone, schema has `$defs.Retention` since 23:30.
- Current defect (m03, 12-08 10:28): the failure reported only `Bun v1.4.2 (macOS arm64)` as worker cause, hiding the real crash. `workerCauseV1` fell back to the last line, which is the runtime's version footer.
- Fix: `🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧵️process/🟨️.mjs` `workerCauseV1` now drops the `Bun vN` footer, prefers the last non-stack-frame line as fallback, and also recognises panic/crash/segmentation/out of memory/abort as naming lines.
- Tests: `🏡️resident/🧪️tests/🗣️restart-cause/🟦️.ts` new case for footer/frames/panic; repaired 4 stale expectations (error.message is now the machine line `failed build.resident.slice-worker-exited-with-code {...}`, `refusal.fields.message` is `RepoError: <message>`, `code` is `failed` in `🚀️bootstrap.json`).
- Result: 12 of 15 pass. The 3 remaining (startup-provider/bootstrap tests, `🚀️bootstrap.json`) time out at 15 s because each real Bun process boot took 9-10 s under fleet load; not related to the change. Consider a load-scaled timeout there.
- Open: the underlying m03 crash cause stays unknown until the next failure prints with the fix; the host log `.cache/f/host-log/host-a7f0a1dd9381.log` was not present locally.

## Files changed
- `🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧵️process/🟨️.mjs`
- `🏗️build/🏡️resident/🧪️tests/🗣️restart-cause/🟦️.ts`, `🚀️bootstrap.json`
- `🏗️build/⌨️command/⚙️runtime/🧪️tests/🟦️.ts` (new)
(all under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`)

## Verification
`repo test-file` on the three test files above (runtime 15/15, cargo-execution-absent 1/1, restart-cause 12/15 as explained).
