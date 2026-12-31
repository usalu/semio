# c07 final link capacity

Existing official receipts show the pinned c07 path reused all 1,136 upstream units and requested 3,341 MB growth above its 1,577 MB grant (`release-checkout-handoff-2026-12-28.md:679`). The earlier successful 79d7 final grew its reservation to 5,807 MB after its 4,974 MB initial request (`:605`); its success does not disprove c07's 4,918 MB estimate. The 79d7 artifact cannot replace c07: the pinned local-site proof refused its sealed authored descriptor against the emitted model (`:509`).

The official scheduler already serializes the final frontend, backend and Wasm linker, as described in `native-build/🧩️component-pass/🧵️job-slots/🟦️.ts:397` and tested in `native-build/🎟️admission/🧪️tests/🧵️frontend-threads/🟦️.ts`. No supported exact-action setting was found to lower the issued growth request. Prior read-only fleet status showed no currently ready eligible offload in the recorded sample (`release-checkout-handoff-2026-12-28.md:679`). These observations do not prove a general impossibility or a current fleet state. No compiler, configuration change or remote operation was started for this audit.

Run 6's exact lines are `🗑️generated/native-raster-browser-site-c07-pinned-2026-12-30.log:31573–31599`: 4,918 MB grant, then 5,595 MB overhead need, timeout, and 1,808 MB broker budget. The 677 MB difference at the overhead request is the rounded non-compiler charge at that earlier point. The later 3,110 MB grant/budget difference is not necessarily that charge: `🎟️admission/🟦️.ts:787–788` clamps the grant by physical capacity less reserve before subtracting `nonCompiler()`.

The component-pass sampler (`🧩️component-pass/🟦️.ts:536–541,693–702`) sums the driver's RSS and the RSS of its tracked direct child PIDs; the broker retains the maximum over the preceding 10 seconds (`🎟️admission/🟦️.ts:774,784,1346–1347`; policy `nonRustcWindowMs=10000`). It is not a measurement of arbitrary host processes. The retained log does not identify the sampled PIDs, each RSS, sample time or contemporaneous physical cap at the budget line, so it cannot establish a specific task descendant, overlapping charge, or accounting defect. Those per-sample values and the exact broker cap would be needed to distinguish them.

## Standalone describe route

`repo dev browser-describe raster --snapshot-root /Users/ueli/.l/raster/o/3f08/c/c07dbd7325ae` expands to `components describe raster --profile release --facet browser --snapshot-root <root>` through `🌐️browser-describe/🟦️.ts:10–21`. The pinned browser-site invokes the same function and selection (`🌐️browser-site/🟦️.ts:30–38`), but first imports the site session, distribution, Vite and support producers and holds support generations. Standalone describe avoids those site-specific imports and holds during its native work. Direct `repo components describe raster --profile release --facet browser --snapshot-root <root>` uses the same `ComponentsScript` and `describeComponentsV1` without the dev wrapper.

This establishes matching semantic arguments, not an actual cache hit, identical issued capabilities, measured memory savings or interchangeable held site proof. Each invocation must have valid Original, network, source and toolchain authority; compare its actual action key and emitted component/model receipts. A later pinned site must still run its own official producer and held support-generation checks, which may reuse content-addressed output if all inputs match. No build was started by this audit.

## 07:45 UTC follow-up

The accepted repository blocker `g1-m18-1304` was confirmed with the c07 lane match, the run that reached 4,918 MiB and then needed another 677 MiB, the repeatable 1,136-unit reuse, and g1-m12’s stale readiness record. The standalone component owner remains active.

The host process inspection in `20261230T074407993Z-67824-zm7z6v` found one zombie with zero resident bytes. The old 725 MiB managed command listed under ExWkv8 belongs to the deliberate recovery-directory holder from `RESTORE-FLEET-WORKER-G1-M18-READINESS`. It rescans un-reconciled recovery directories every 30 seconds. The owner ticket explicitly keeps those holders active while reconciliation is open. No process or recovery directory was stopped, reaped or removed.

## 08:30 UTC follow-up

The upfront 5,807 MiB c07 compile request remains at position one in the managed scheduler. The expanded Chromium proof finished at full admission during the period when the native driver was waiting outside its former incremental retry loop. The latest fleet headroom view shows g1-m14 and g1-server with execution agents in `refusing` state. The only nominally free worker, g1-m12, shows no executor. Both CLI and MCP readiness-wide queries returned a store-read failure. No ready peer has been verified for the pinned component.

A targeted read-only check of the idle-looking Repo MCP service grants found live parents and no ownership receipt establishing an abandoned Raster process. The service and recovery owners remain active.

The Windows peer g1-m05 had enough memory in its last cached host record to warrant a direct check. Authorized mesh ping `20261230T083231709Z-7125-65v3xi` responded, but direct status `20261230T083246310Z-8373-97qpvh` reported a deliberate pause in replica synchronization, no native executor, and an exhausted worktree boot due to missing `sealedFileV1`. Its disk availability was 15,556,562,944 bytes against the worker’s published 25,769,803,776-byte floor. The stage-specific readiness check on g1-m14 reported a native build failure in its cache custody library. These direct checks did not reveal a verified alternative executor, and preserved the other workers’ operating intent.
