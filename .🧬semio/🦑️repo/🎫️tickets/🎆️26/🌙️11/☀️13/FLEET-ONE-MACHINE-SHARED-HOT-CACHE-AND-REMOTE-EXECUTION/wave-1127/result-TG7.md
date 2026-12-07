# TG7 result: why the snapshot check missed on TC1o

Restaged in place as TG6 (queued after TG5; precheck: TG5 OK, TG6 OK). No separate TG7 stage, the fix belongs to the unlanded declaration module.

## Cause of the 51 errors
Not lossy declarations and not the live errors breaking them. The 49 errors the shadow check printed are the same file/line/code set that the full check prints for TC1o's 31 checked files (compared exactly: only difference, 2 extra lines in non-checked files read as sources). Those errors are real: TC1o's checked test files fail in live today (59 errors in the live library closure, 49 of them in these 31 files). The first TG6 wrapper accepted only a clean tsc status, so any non-green stage (including an expected red) went to the full check, which then reproduced the same errors.
Second fault: the shadow check printed paths relative to the shadow tree, so the gate would have counted its errors as "elsewhere"; now rewritten back to overlay paths (new vector, tests 4 pass).

## Fix (in TG6)
The shadow result is the verdict unless a module is unresolved (TS2307/2792/2306/6053) or there is no snapshot; then the full emit run judges and extends the snapshot. Fixture test with real tsc: pass, type error identical to the full check, changed dependency read from source, missing module triggers emit.

## Measured on TC1o (real gate, load 55-60, fresh cache)
- cold (full check + snapshot emit): 244 s (was 293 s)
- warm (shadow): 27 s (was 93 s), same verdict as the full check: 49 errors, 3 declaration drifts, 31 files, 0 importers.
- Cold stays above 120 s: it is the one-time full check plus the emit. Follow-up: seed the snapshot from a background harvest after a land so no landing pays it.

## Live errors (59, from a full check of live at 07:25), by module
Not fixed here: they sit in files other agents are editing right now (RL1b, scheduler, resident, birth) and the gate no longer depends on them. RL1b covers remote-execution/server:52 and cargo preparation:99.
- 1 ⚡️caching/🚀️bootstrap/🛠️tools/📥️use/🧪️tests/🔍️binding/🟦️.ts
- 3 ⚡️caching/🦀️cargo/📦️units/📥️descriptor/🕸️graph/🧪️tests/🟦️.ts
- 2 ⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🔁️refused-unit/🟦️.ts
- 1 ⚡️caching/🧪️tests/🎮️playground-engines/🟦️.ts
- 3 ⚡️caching/🧪️tests/🎮️playground-engines/🧪️tests/🟦️.ts
- 4 🎛️commands/🌱️birth/🟦️.ts
- 3 🎛️commands/🛠️dev/🌱️birth/🧪️tests/🎫️hub.test.ts
- 5 🎛️commands/🛠️dev/🎮️playground/🕸️lazy/🧪️tests/🟦️.ts
- 1 🎛️commands/🛠️dev/🎮️playground/🧊️wgpu/🧪️tests/🟦️.test.ts
- 2 🏗️build/🌐️remote-execution/🖥️server/🟦️.ts
- 1 🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts
- 3 🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/cad-budget.test.ts
- 1 🏗️build/🌡️host-capacity/🧪️tests/🛑️cancellation/👶️scheduler.test.ts
- 1 🏗️build/🌡️host-capacity/🧪️tests/🛑️cancellation/🗓️scheduler.test.ts
- 1 🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧵️process/🛡️overlay/🧪️tests/🟦️.ts
- 2 🏗️build/🏡️resident/🧪️tests/🏃️slice-run-alone/🟦️.ts
- 1 🏗️build/🏡️resident/🧪️tests/🔭️all-generations/🟦️.ts
- 1 🏗️build/🏡️resident/🧪️tests/🧷️grant-floor/🟦️.ts
- 3 🏗️build/🏡️resident/🧪️tests/🪫️reservation-shrink/🟦️.ts
- 2 🏗️build/🔬️typecheck/⚙️compiler/🧪️tests/🟦️.ts
- 3 🏗️build/🗓️scheduler/🧪️tests/🎫️submission/🟦️.test.ts
- 1 🏗️build/🧭️invocation/🕰️settled/🧪️tests/🟦️.ts
- 3 🏗️build/🧰️tool-setup/📈️step-progress/🧪️tests/🟦️.ts
- 1 🔨️modules/🏃️process/🎛️owned-execution/🪦️death-note/🟦️.ts
- 1 🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts
- 2 🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧯️progress/🟦️.ts
- 1 🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧯️available/🎫️broker/🟦️.ts
- 1 🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/🧪️tests/🎰️parallelism/🟦️.ts
- 1 🔨️modules/🛂️manifest/📋️app-definition-refresh-and-context-menu/🟦️.ts
- 1 🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts
- 3 🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/👓️reading/🟦️.ts
Clusters: test files with mocks typed loosely (expect(...) on unknown/undefined, about 30), stale imports of renamed exports (manifest generated WindowEngagementUtilityRequest, load remoteExecutionAvailableMegabytesV1, resident sliceQuietSinceV1), birth NativeBuildCallerCapabilitiesV1 vs Record<string,unknown>, completion reading implicit any[] items, scheduler tests class string vs union.
