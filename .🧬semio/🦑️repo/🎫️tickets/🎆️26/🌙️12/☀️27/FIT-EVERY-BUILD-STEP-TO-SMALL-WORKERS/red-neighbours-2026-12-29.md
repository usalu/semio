# 🟥 Ten red neighbours of the capacity gate (29 December; red with live's admission too)

Run bounded on the hub in a linked copy of the checkout (03:59). In the normal `repo stage test` run of the same night (03:10 to 03:41) the picture was:
- **1, 8, 9: red there too.** **10:** that file was red there as well, in another case (the scheduled run and SIGINT).
- **2: green there.** So its error comes from the linked copy.
- **3 to 7 (`planned-grant`): nobody knows.** The normal run does not judge this file at all: it is run as a case of `🥒️.feature`, its adapter lacks `export default defineTestAdapter`, and it ends as "not verified". My earlier sentence that these were green in the normal run was wrong.

| # | File | Test | First lines of the error |
|---|---|---|---|
| 1 | 🧪️tests/🪆️nested/🟦️.ts | a plan the parent grant can carry only in part is admitted within the grant with what it holds, books no second grant, and gives the room back | error: expect(received).rejects.toThrow(expected) / Expected promise that rejects / Received promise that resolved: Promise { <resolved> } / at <anonymous> (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/🪆️nested/🟦️.ts:31:213) |
| 2 | 🧪️tests/🪜️phases/🟦️.ts | authored native recovery keeps its execution grant without reserving for graph work | error: Physical Source revision ancestry required: 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client / at filesystemShapeErrorV1 (🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🌊️races/🟦️.ts:115:75) |
| 3 | 🧪️tests/🛰️planned-grant/🟦️.ts | planned dependency phase: waiting-reader-then-running | error: Single-link regular Native storage backing required: /Users/ueli/Documents/semio/.cache/scratch/49042-process-YOId2E/pg-GuHiri/.cache/b/l/fixed.dir / at nativeStorageAnchorsV1 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/🟦️.ts:86:528) / at nativeStorageBackendOfDirectoryV1 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/ |
| 4 | 🧪️tests/🛰️planned-grant/🟦️.ts | planned dependency phase: cancelled-reader | error: Single-link regular Native storage backing required: /Users/ueli/Documents/semio/.cache/scratch/49042-process-YOId2E/pg-GdRgkh/.cache/b/l/fixed.dir / at nativeStorageAnchorsV1 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/🟦️.ts:86:528) / at nativeStorageBackendOfDirectoryV1 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/ |
| 5 | 🧪️tests/🛰️planned-grant/🟦️.ts | planned dependency phase: command-without-dependency-read | error: Single-link regular Native storage backing required: /Users/ueli/Documents/semio/.cache/scratch/49042-process-YOId2E/pg-8HbOFZ/.cache/b/l/fixed.dir / at nativeStorageAnchorsV1 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/🟦️.ts:86:528) / at nativeStorageBackendOfDirectoryV1 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/ |
| 6 | 🧪️tests/🛰️planned-grant/🟦️.ts | planned run: a-planned-run-waits-small-and-executes-full | error: executes with the full request / Expected: >= 5000 / Received: 4679 / at <anonymous> (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/🛰️planned-grant/🟦️.ts:152:72) |
| 7 | 🧪️tests/🛰️planned-grant/🟦️.ts | a bounded projection fits beside a blocked execution request and releases its reservation | error: Execution did not fit / at <anonymous> (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/🛰️planned-grant/🟦️.ts:216:107) / at <anonymous> (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts:641:21) / at <anonymous> (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts:458:40) / at <anonymous> (🧰️framework/🛍️products/🦑️repo/ |
| 8 | 🧪️tests/🛑️cancellation/🗓️scheduler.test.ts | scheduler cancelled drains a waiting capacity request | TypeError: undefined is not an object (evaluating 'job.runner') / at <anonymous> (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/🛑️cancellation/🗓️scheduler.test.ts:22:118) / at evaluate (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/💾️store/🟦️.ts:189:19) / at transact (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/💾️store/🟦️.ts:205:21) |
| 9 | 🧪️tests/🛑️cancellation/🗓️scheduler.test.ts | scheduler lost drains a waiting capacity request | error: expect(received).toBe(expected) / Expected: true / Received: false / at <anonymous> (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/🛑️cancellation/🗓️scheduler.test.ts:21:181) |
| 10 | 🧪️tests/🛑️cancellation/🟦️.ts | capacity run direct holds its grant while the grandchild handles SIGTERM | error: expect(received).toBe(expected) / Expected: 143 / Received: 0 / at <anonymous> (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/🛑️cancellation/🟦️.ts:63:32) |

## First look (read, nothing repaired)
- The three red files date from 20 December, the gate itself (`🌡️host-capacity/🟦️.ts`) was last changed on 28 December, 04:33. So tests that expect an older rule are likely, not shown.
- 8: the test takes the first job of the store as soon as a capacity request is queued; there is none yet ("undefined ... job.runner").

## Result, 29 December, 08:32

| # | Cause | Where |
|---|---|---|
| 1 | test: 800 MB available with "normal" pressure, which the measuring never reports together | `capacity-neighbour-tests-stage` |
| 2 | only the linked copy; green in the normal run | nothing to do |
| 3-5 | test: a folder where a regular backing file is demanded; then a waiting grant of 640 instead of 512 MB, and a neighbour that left it no room | same stage |
| 6 | test: written before the lane for small requests | same stage |
| 7 | test: a fresh grant is charged only what it reaches within 30 s (`rampLookaheadMilliseconds`) | same stage |
| 8, 9 | test: took the fingerprint's request for the command's | same stage |
| 10 | **product fault**: `capacity run` (TypeScript path) returned the child's 0 after a stop; the Rust path is right | `stopped-run-is-never-a-success-stage` |

Measured: `planned-grant` 13/13 three times, `nested` 4/4, scheduler 2/2. Number 10: old code 0 instead of 130 and 143, new code 6/6.

Look-ahead and small workers (measured in the test, 16 GB simulated): beside a fresh grant of 5,200 MB another 3,074 MB were admitted, 1,731 MB more than lie above the floor. Intended rule; until the ramp ends only the watchdog protects the host.
