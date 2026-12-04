# Hub I/O Verification

On 2026-12-02, the repository tool registry launched the installed Vitest 4.1.12 directly, independently of the stalled project graph. Both commands exited successfully:

- `repo tools exec vitest -- run '🌎️hub/🧪️tests/🚪️io-matrix/🧪️route.test.ts' --no-file-parallelism`: one file, two tests passed. The cases compare route decisions against the language-neutral fixture and Ajv, and check hosted XLSX editor selection.
- `repo tools exec vitest -- run '🌎️hub/🧪️tests/🚪️io-matrix/🧪️xlsx-package.test.ts' --no-file-parallelism`: one file, three tests passed. The cases compare ZIP package equivalence with independently decoded parts, check matrix sentinel pins, and reject duplicate parts.

These are focused contract checks. They do not start a Hub server or establish end-to-end import, editing, export, or multi-user behavior.

## Live Hub Attempt

On 2026-12-02 `repo run os-hub:dev --detach --wait-ready` captured the source snapshot and reached the project graph slice, but did not start a server. The repository reported 4.72 GiB free on C: versus a 12 GiB requirement and started collecting derivable caches. The attempt was cancelled. No listener was present on ports 8787, 6070 or 7661 when checked. A targeted `repo run os-hub:io-matrix --local-hub --locale en --only stdio-office/xlsx --out <ticket>/🗑️generated` was also cancelled during snapshot preparation after the capacity finding. Direct invocation of the package script was refused because it requires the original parent Script process invocation; it is not a supported bypass.

No live browser, proxy, import/edit/export or multi-user result was obtained. Rerun the targeted matrix through `repo run` after sufficient disk capacity is available; its local-hub route provisions a credential and starts its own service. No Hub source was changed based on these blocked attempts.

A subsequent process and listener inspection found no remaining Hub or matrix launcher, nor listeners on ports 8787, 6070 or 7661. The matrix local route owns its Hub and shell on dynamically allocated ports; it builds the host, materializes the stdio, stdio-office and GIS trusted catalog, provisions a private credential, and starts both services. A separate dev launch is unnecessary. The targeted `stdio-office/xlsx` run is the narrowest existing managed browser route identified; it still performs the full catalog setup.

After C: headroom was increased to 13.95 GiB, the scoped matrix was retried once through `repo run`. Snapshot capture completed and capacity was admitted, but project graph setup failed before launching the Hub. The graph service reported the same unexpected failure three times (reference `0754f16e`): `Actual original detached Native mount directory required`, originating in `requirePhysicalReceipt` during native recomputable capsule retirement and budget opening. The command exited 1. This is an infrastructure/setup failure, not an observed XLSX product result. The temporary transcript is in `🗑️generated/hub-matrix.log` while the shared ticket remains active.

The graph failure was traced to an imprecise mount inode read: the published inode `23080948090405194` matched the actual bigint filesystem stat, while the number-valued stat rounded it to `23080948090405190`. Whole retirement now reads the mount and backing device as bigint, preserves the existing receipt and anchor checks, and compares the exact identity. A new language-neutral fixture tests equal and adjacent large inodes against SQLite; the focused Bun test failed before implementation and then passed (1 test, 7 assertions). The entry and task implementations were promoted through `SEMIO_REPO_SEAL=promote`. A subsequent managed matrix invocation passed the former retirement failure and proceeded to scan the graph inventory. This observation does not yet establish Hub or browser behavior.

### Active Scoped Matrix

As of the current run, tool session `96248` owns PowerShell PID 51836, repo PID 50104, and its Bun door PID 50856 on this Windows machine. The graph service is separate; its project inventory has reported progress beyond 1,695 owner checks. The command is still running and has not launched Hub. No separate repository run ID has been reported in its output. Reproduce only after that process completes or is deliberately cancelled:

```powershell
repo run os-hub:io-matrix --local-hub --locale en --only stdio-office/xlsx --out 'C:/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/🗑️generated'
```

At about 1,955 seconds, the graph service reported its slice worker had grown to 19,335 MB above the 5,525 MB plan limit. It automatically reduced the work (step 1 of 6), retaining inferred projects, and started another inventory pass. The original matrix process remained running; no Hub or browser result was produced at that point.

At 1,404 of 1,598 owners in the reduced pass, another worker exceeded its 5,135 MB plan guard at 8,217 MB; the service again reduced the work and seeded owner facts from the memo. The plan-stage schema documents `SEMIO_GRAPH_PLAN_LIMIT_MB` as a numeric stage limit or `off`, but the resident slice pool derives its own host ceiling and only checks this variable for `off` in the resident process. A numeric command-local override of the observed guard was not established. `repo run --help` documents `--exclude-dependencies`, which reads only the task owner while retaining the genuine invocation and capabilities; it is a candidate for a subsequent run if the present attempt fails, not proof that all matrix prerequisites are available.

The next pass reached at least 1,590 of 1,598 owners, then a worker grew to 7,056 MB above its 6,011 MB plan cap. The service again reduced the work and began reading the admission memo. The same matrix session remains active; neither service startup nor a browser result has been observed.

A bounded inspection found no staged `🌎️hub/📦️packages/🦀️rust/dist/build-dev/os-hub.exe`, no debug or release executable in the usual workspace `target` and `🌎️hub/target` locations, and no `.🧬semio/🌐hub/hub-dev/trusted-catalog/current.json`. The managed host route requires a completed producer token and rechecked digest and receipt; merely locating an unbound cached executable would not establish that authority. The existing `os-hub-ts:boot-watch --restarts 0` is a smaller real-process readiness and catalog-observation test, but requires `OS_HUB_BINARY` or managed build-dev and a published catalog. These inputs were not found in the bounded locations, and boot-watch does not test XLSX.

The third reduced pass subsequently reported `owners done 1598 of 1598`, a milestone not reached by the earlier passes. It remains in owner-reading round 1 and reports the slice worker silent while the graph service retains the plan. The same session is still active; no Hub or browser result is available.

The full graph attempt ultimately exited 1 before the target: after owner completion and a second inventory pass, source-fact reuse failed with `Inference reference traversal capacity exceeded` (host reference `d318281a`, `captureInferenceInventoryReferencesV1`). The wrapper also reported 19 of its observed source files changed during the run. No Hub/browser result was obtained. The next attempt uses the documented `--exclude-dependencies` owner-only route, which keeps the genuine task invocation and lets the target provision its own prerequisites.

The owner-only replacement is tool session `96704`, PowerShell PID 17376, repo PID 53980, and Bun door PID 14460. It passed snapshot and graph to `source.served`, but the storage collector reported 11.34 GiB free below a 12 GiB requirement; the captured chunk did not retain the partition label. A later C: reading was 15,611,506,688 bytes (14.54 GiB). No readmission or target execution has been reported, and the same process remains active.

The collector subsequently identified C:, freed 3.11 GiB from `land-overlays`, and admitted the command with 14.45 GiB free. The owner-only graph inferred one `os-hub` project and reported `graph: plan answered and verified`. The wrapper then printed `repository:command failed with exit code 1` and exited 1, reporting three snapshot files changed. No target, Hub or browser output and no specific failure cause were emitted. Session `96704` is no longer active; this attempt does not establish XLSX behavior.

A single streamed owner-only rerun (`repo run os-hub:io-matrix --exclude-dependencies --output=stream -- --local-hub --locale en --only stdio-office/xlsx --out <ticket>/🗑️generated`, session `50439`) passed the graph and exposed a stale dependency generation receipt: the Nx patch input's identity changed. The runner entered dependency sync. After the previously held store became available, it skipped fleet adoption for six non-relocatable links, scanned ownership and current input, and advanced through store-input replay. It remains active; a stale receipt is observed on this rerun but the earlier silent failure cannot be conclusively attributed to it. No Hub/browser result has been produced. Temporary transcript: `🗑️generated/hub-owner-stream.log`.

The sync then entered `dependencies:publish-binding`; its checkpoints reached 88 bindings, each latest batch of eight reporting eight changed. It remains active in session `50439`; no total binding count or end time has been reported.

The same dependency sync reached 184 published bindings; the latest batch of eight took 131 seconds. The session remains active and has not yet started Hub.

The same session subsequently reached 232 bindings; the latest batch of eight took 234 seconds. It remained in dependency publication with no reported total or Hub startup.

The streamed run is owned by PowerShell PID 36816, repo PID 18692, and Bun door PID 52044. At binding 256 its full input fence took 266 seconds; publication subsequently reached 304. No binding total, Hub startup, or browser result was reported.

Publication advanced beyond binding 320 and verified generations; the Hub scope switched to epoch 4. Preservation retained six protected generations. The subsequent one-target graph answered and verified, then Nx requested fresh admission (exit 76). The runner automatically restarted once of six allowed, retaining its 8-job, 8190 MB grant, and is reading the graph again. The outer session remains active; no Hub or browser result is established.

The replacement graph passed and entered native fixed-image preparation. It is waiting for the shared image lease held by live PID 52148, under Bun PID 53024 and repo PID 47024 running `repo tools setup all`. This potentially external process was left intact. C: had 23,108,472,832 bytes free when checked. The same Hub session remains active; no Hub or browser result has been produced.

The same image lease wait exceeded 90 minutes while its holder remained live. C: later had 16,640,806,912 bytes free. Session 50439 continued waiting; no server or browser result was observed.

The tool runtime was replaced while polling, losing attachment to session 50439. The actual PowerShell PID 36816, repo PID 18692, and Bun PID 52044 remained alive, and the transcript continued to grow. Its last observed lease wait was 16,409 seconds against the same live holder PID 52148. No restart, cancellation, server, or browser result was observed.

After approximately 16,572 seconds in the image wait, a nested stage reported `Concrete captured workspace path required` for the retained Vite `index.js` (reference 3eeb7ef4). The original process tree remained active and began another graph inventory. C: had 24,822,931,456 bytes free; no server or browser result was observed.

### Captured Vite path obstruction

The sole owner-only Hub invocation remains owned by PowerShell PID 36816, repo PID 18692, and Bun PID 52044, with output in `🗑️generated/hub-owner-stream.log`. Its nested source capture failed with reference `3eeb7ef4`: `Concrete captured workspace path required: ".cache/b/d/m/j/b0de4636ca62b5e847f8/node_modules/vite/dist/node/index.js"`. That file exists. The logged importer is `🏗️build/🔬️test-file/🧪️vitest/🟦️.ts`, which imports `vite`, reached through the remote execution and graph source closure. `walkNxAuthorizerSourcesV1` skips declared external modules for source capture, or identifies installed paths only in installed mode; otherwise it passes the real resolved path to `nxAuthorizerWorkspaceCandidateV1`, whose captured workspace policy rejects `node_modules`. Thus this is a source-closure classification obstruction, not a missing Vite file. A safe correction requires the authoritative module declaration and tests; no source policy or receipt was weakened. After this nested failure, the outer supervisor continued, and its current slice retries exit 75 because `📋️build-owners.json` authority changed during inference.

A neutral installed-tool fixture reproduced the Vite classification failure. The owned installed-package list now includes `vite`, which is declared by the root package and lock, and the snapshot compiler applies that same list when retaining native external imports. This leaves workspace source path rejection and the separate installed-mode package provenance checks intact. The direct focused capture test passed after failing before the change. A separate snapshot compiler test, using mocked resource-control checks, compiled and executed the fixture and matched an esbuild external-bundle oracle (one test, three assertions). The stronger test using an actual issued parent and Node is present but its managed `repo tools exec bun` launcher repeatedly failed while a concurrently edited `🌡️host-capacity/🪆️nested-extension/🟦️.ts` was missing; direct invocation correctly refuses the missing original parent. The existing Hub invocation remains alive and continued scanning the graph inventory; the complete Hub workflow has not yet been established.

After the repository launcher recovered, managed-light Bun passed the installed-Vite source-capture fixture. The stronger Node replay still required an issued parent, which the light tool launcher does not provide. It therefore did not exercise the compiler under original custody. The previous long-lived Hub process IDs were absent at a later check and its last log entry was graph inventory with no terminal result and no server readiness.

## December 3 continuation

A current Vitest run passed the two route tests and three XLSX package tests together. The managed owner-only browser matrix restarted after verifying the prior owner and listeners were absent. This run selects only stdio-office/xlsx with its private local Hub, locale en, and generated output inside the existing ticket. Session 11020 is live at source capture. Runtime results remain pending.

The first resumed owner exited 1 before dispatch because the Hub matrix target fixes release and the surrounding FEM environment selected prototype. The sole replacement explicitly selects the target's release mode, retains the same managed scope, and logs in generated/hub-owner-current-release.log.

Release-mode owner 3282 captured digest bcfb6a0db8b0 for 177,188 source files and continued to the one-target project graph scan, which observed more than 58,000 source facts. The prior build-mode conflict did not recur. No service startup, browser edit, or workbook round trip has been observed in this run.

The current Hub owner's graph service took another pass when the shared build-owners manifest changed. Its replacement round admitted the exact owner and is still alive at the graph handoff. No browser result is claimed.

Owner 3282 subsequently exited with a generic code 1 after reporting changes to 281 files in the 177,188-file source snapshot. It produced no workbook round-trip result. Session 5070 started the same scoped release matrix after this terminal exit, with the typed stale-publication restart fix present and a separate log at generated/hub-owner-typed-refresh.log.

## 12:42 CET release retry

The last ordinary XLSX matrix ran the native plugin descriptor Cargo recipe and printed its phase receipts. Its graph publication rejected the stale source manifest. Automatic restart 2 then hit `snapshot-base-lock-busy` and fell back to the live tree before the nested capture failed again. The final log recorded 60 changed paths among 177,270 observed source files, including unrelated WFC sources. The process handle was gone and a targeted process-table scan found no actual matrix command.

The lease contention fix now avoids writing speculative lease directories during a live incumbent's turn. The Windows and Linux physical regressions passed. The ordinary release matrix restarted via its owner-only target with a single parallel task, PID 31052. The existing managed prerequisites and actual private Hub browser route remain the acceptance path. Workbook results are pending.

## 16:50 CET local authenticated matrix

The release owner using the earlier snapshot path exited 1 after the nested snapshot base lock timed out and real source changes invalidated planning. The authored entry point requires an issued parent, as confirmed by its direct invocation rejecting ordinary shell context. A fresh ordinary release target now skips the optional top-level snapshot capture using the repository's existing opt-out. The target still waits on the repository graph service and retains its exact native release admission and private local Hub path. The current request is scoped to the XLSX workbook and writes its artifacts under the ticket.
