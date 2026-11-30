# Fresh note guest: parent-grant admission fix

## Root cause

`gw-component-build6.txt` failed with "compiler needs an estimated 5411 MiB but its parent memory grant allows 4446 MiB".
The run's reservation grew in place during the build (512 -> 2574 -> 3510 -> 4446 -> 5382 -> 6318 -> 7254 MB), but the compiler admission broker read the parent allowance once, at start (`parentCompilerMemoryAllowanceBytesV1` in `component-pass`), and kept the 4446 MB it saw when the broker was created. The final `semio_hub_note_component` unit (5411 MiB) was therefore refused against a stale value while the live grant already held 7254 MB. In-place growth of the grant (`serialCompilerGrowth` is only for the Norm closure script) never reached the broker.

## Fix (general)

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts`: `startAdmissionBrokerV1` takes `liveParentMemoryAllowanceBytes`; `followParentGrant` re-reads it on every admit request and every schedule pass and adds only rises to the allowance (supplementary growth stays booked separately).
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts`: the component pass hands the broker the live reader (`parentCompilerMemoryAllowanceBytesV1(inputEnvironment)`, which reads the ledger row).
- Test: `admission/🧪️tests/🪆️parent/🟦️.ts` "broker follows a parent grant that grew in place after it started" (SQLite oracle for the precondition); 6/6 pass with the repo's bun.

## Build and probe

See the sections below (updated as results land).
