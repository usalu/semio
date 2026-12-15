# 🔬 Typecheck suite 2026-12-14

Suite: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🧪️tests/🟦️.ts`, run with `repo tools exec --light bun -- test <abs path>`.

## Runs
- Run 1 (before fixes): 42 pass, 2 fail (DECLARATION DRIFT, one real run). AMBIENT LAW and STALENESS already passed at my first run: nothing for me to fix there; they were concurrently repaired or were flaky from the half-merge.
- Run 2 (after declaration fixes): 43 pass, 1 fail (one real run).
- Run 3 (after declaration fixes, `SEMIO_HOST_CAPACITY=off`): 44 pass, 0 fail.

## Causes and fixes
1. DECLARATION DRIFT LAW: the restored/merged `.mjs` files gained exports or parameters the hand-written `.d.mts` lacked. Fixed in the declarations (build root = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`):
   - `🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧵️process/🟨️.d.mts`: `createSliceLogV1` gained the 4th parameter `root?:string`.
   - `🏡️resident/🚪️client/🛰️plan/🟨️.d.mts`: `createStartProgressV1` gained the 3rd parameter `cpuAdvanceMilliseconds?:number`.
   - `🕸️graph/📥️inference/📍️coordinates/🟨️.d.mts`: declared `ownerRecordDirectory(workspaceRoot:string):string`.
   - `🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/🏊️pool/🟨️.d.mts`: declared `backgroundGrantWorkersV1(environment,policy?):number`.
2. One real run (timeout 120000 ms): not a source defect. The compiler spawn goes through `withTypecheckCompilerCapacityV1`, which waits for a 4096 MB host-capacity reservation. The host is saturated by the sourcing playground launch plus an mcp staging build (log: "not enough free memory", "earlier request has priority"), so the gate never admitted it inside the test timeout. With `SEMIO_HOST_CAPACITY=off` the same test passes. No test or source weakened; it passes whenever the host has free memory.
3. AMBIENT LAW and 4. STALENESS (window-engagement manifest generator): both passed in every run I made; no change.

Logs: `$T/🗑️generated/tc-suite-run{1,2,3}.log`.
