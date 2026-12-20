# TypeScript Serve Stop Requires Recorded Exit

The stop command previously compared two status projections. A recorded failure phase could cause it to return success before the supervisor had recorded the child’s exit. The new neutral fixture reproduced this with the supervisor still live. The command returned 0 where the contract expected timeout 3.

TypeScript stop now reads complete journal rows for one launch and checks for its explicit exit event. An observed failed phase can stay pending while the supervisor remains responsive. The command verifies the matching cooperative launch file before writing a stop request or accepting recorded completion, and refuses native-marked generations. Polling preserves launch and child identity as the supervisor settles. An absent, changed, or unproven generation returns the existing unproven result. Status retains its liveness projection.

The neutral fixture and independent SQLite oracle cover a live failure, a late exit following failure, an already settled failure, missing launch proof, a native custody marker, an invalid supervisor PID, a torn final row, and an exit before the start. The focused run included the existing cooperative stop fixture and both real detached-supervisor fixture tests. It passed four tests and 111 assertions.

## Verification command

From the repository root, run:

```sh
SEMIO_REPO_SEAL=sealed SEMIO_REPO_SELF_REINSTALL=off repo --language=en tools exec --light bun -- test './🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/🧪️tests/🟦️.ts' -t 'serve stop waits for a recorded exit|cooperative serve stop|start --wait-ready on a detached real supervisor|start puts the repo run'
```
