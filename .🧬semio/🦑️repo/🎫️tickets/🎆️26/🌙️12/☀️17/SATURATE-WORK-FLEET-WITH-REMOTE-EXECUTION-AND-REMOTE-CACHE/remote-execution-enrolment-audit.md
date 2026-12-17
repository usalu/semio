# Remote Execution Enrolment and Offload Fallback Audit

Read-only audit on g1-server (192.168.178.70), 2026-12-17 (times in UTC unless marked local; local = UTC+1). No source or git state was modified.

Code root: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/` (abbreviated RE/ below).

## 0. Corrections to the premise

- The scheduler is NOT at two workers. `remote_execution_status` lists five registered workers: g1-m02, g1-m03, g1-m07, g1-m15 and g1-server (concurrency 10, 10, 10, 10, 8). Evidence: `build-scheduler.log` lines `15:12:51`, `15:12:59`, `15:13:20`, `15:13:29`, `15:15:08`, `15:15:34` (local). Log timestamps are UTC, so these are 14:12Z to 14:15Z.
- Process 10503 is not a second scheduler. It is an orphaned supervisor (PPID 1). Its only open handles are the `build-scheduler.log` file descriptors. The live scheduler is its child 66330, which owns `192.168.178.70:8980` and `:8981` and all worker connections. See section 3.

## 1. Why only some machines join

### 1.1 The join flow

1. Each machine runs the `agent` sidecar role: `RE/🛰️sidecar/👷️agent/🟦️.ts`. It calls `checkRemoteExecutionAgentReadinessV1` (`RE/🛰️agent/🩺️readiness/🟦️.ts:7-17`). This returns the reason the worker is absent: `policy-off`, `identity-unregistered` (no worker key in `.cache/f/identity`), or `sandbox-unavailable`.
2. The sidecar also checks `partition-detached` (cache area detached) and `no-toolchain` (no rustc in the checkout), at `RE/🛰️sidecar/👷️agent/🟦️.ts:126-127`.
3. Only when that `why` is undefined is `worker: true` passed to the agent. The machine then registers with `POST /v1/workers` (`RE/👷️worker/🟦️.ts:589-614`, `registerOnce`). Otherwise it "joins without a worker" and only reports load.
4. Retry: 250 ms doubling to 5 s. After a 401 or 403 the ceiling becomes `remoteCache.refusal.holdMaximumMilliseconds` (`RE/👷️worker/🟦️.ts:39-40`). A refused credential therefore holds for a long time.
5. Headroom: `RE/🛰️agent/🟦️.ts:93-94` sets `headroom:false` when the disk warden refuses, when the policy is draining, or when the load is saturated. A worker can be registered and still receive no work.
6. Scheduler side: the scheduler accepts registrations through its fleet gate (`RE/🛰️sidecar/🗓️scheduler/🟦️.ts`, `createFleetGateV1`). It logs `worker-joined`.

### 1.2 What gates joining

| Gate | Where | Observed effect |
|---|---|---|
| Readiness child stages `native` / `dependencies` / `repo-mcp` | `RE/🛰️sidecar/🚦️ready/` | fleet workers show stages 1 to 3 of 5 |
| `replica-catching-up` | fleet worker refusal | g1-m01 (13 events), g1-m12 (2 events): checkout incomplete |
| `loop-failed` | fleet worker refusal | g1-m06: `undefined is not an object (evaluating 'schema.definitions.Texts.const[language][code].replace')`, a missing text key, retrying every 263 s |
| `collect-disk failed` (code bug) | `fleet-mesh.log` | g1-m13: `The fleet gate could not run collect for g1-server: undefined is not an object (evaluating 'policy.repositoryOwnedImages.includes')` and `meshPolicyV1.disk.buildOutputs.discoverMilliseconds` |
| `boot-fault` exit 101 x8 | `fleet-mesh.log` | g1-m12 |
| Roster rows unreadable | `fleet-mesh.log` | "skipped 14 roster rows ... first: `._g1-m07.json`": AppleDouble `._*` files are read as roster rows |
| Duplicate host label | fleet workers section | `uelis-mac-mini` claimed by g1-m03, m07, m18, m19, m20; `uelis-mac-mini-2` by m03, m07, m18, m19. Joined workers m03 and m07 are affected. Impact on the others is unverified |
| Silent or offline | fleet workers section | g1-m04, m05 (windows, absent), m06, m12, m16 |
| Disk below floor | `fleet-mesh.log` | g1-m13 16 GiB free, below the 24 GiB floor, collecting caches. Lowers headroom only, not join |
| Identity / credential | `identity-unregistered`, 401/403 | not observed in g1-server logs; check each machine's own `build-agent.log` |

Probation and retirement: no probation logic was found in the join path. `retireRemoteExecutionWorkV1` (`RE/👷️worker/🟦️.ts:262`) only removes private action folders of dead workers and does not gate joins.

### 1.3 Why the other ~14 Mac workers are missing

No new `worker-joined` line has been written since 15:15:34 local (14:15:34Z), so the other machines have not reached `POST /v1/workers` on the current scheduler instance. Their join reason is in their own `.cache/f/sidecars/build-agent.log` ("joining ... without a worker: <reason>"). That log is not readable from g1-server. The fleet report above names the likely blockers, which are the rows in the table.

### 1.4 Scheduler restart churn (a major hidden cause)

`build-scheduler.log` shows the scheduler restarting roughly every 10 to 30 minutes between 08:37Z and 14:14Z, each time "code changed, restarting". Examples:
- `2026-12-17T13:46:17Z scheduler code changed, restarting (deferred 120 s ...)`
- `2026-12-17T14:14:53Z scheduler code changed, restarting`

`build-scheduler.counters.json` shows `restarts: 1481`. Each restart resets every registered worker. Every restart logs `workers re-registered 0, restored 0, resumed 0`, so in-flight work is dropped. This feeds `infrastructure` and `operation-lost` fallbacks. The replica daemon's live edits trigger it.

## 2. Offload fallback reasons

Source: `fleet status --section=offload` (`fellBack` 9407, `refused` 1932, `out` 11131).

Counter wiring, `RE/🚀️offload/🟦️.ts:78-90`:
- `declined` set (line 78): `no-idle-machine`, `no-compatible-worker`, `queue-timeout`, `not-portable`, `unmapped-path`, `inputs-too-large`, `no-endpoint`, `no-credential`. These are decided before any remote attempt.
- `fellBack` (line 89): `infrastructure`, `incomplete-inputs`, `path-dependent-output`, `worker-policy`, `pin-failed`. These are attempts that went remote and returned to local.
- `local-slot` and `cheap` are local-first decisions, not failures.

Sum check: infrastructure 7923 + pin-failed 676 + worker-policy 261 + incomplete-inputs 183 + path-dependent-output 49 is about 9092, close to `fellBack` 9407.

### 2.1 `infrastructure` (7923): the largest fallback

Producers:
- `RE/🚀️offload/🩺️failure/🟦️.ts:62` and `:67`. gRPC `UNAVAILABLE`, or any other status, is infrastructure. 401 and 403 give `no-credential`.
- `RE/🚀️offload/🩺️failure/🟦️.ts:73-74` (`classifyOffloadExitV1`). Exit codes in `notRunnable` (126, 127), above `signalAbove`, or negative are infrastructure. 137 and -9 are killed-process cases, handled with a taught peak at `RE/🚀️offload/🟦️.ts:286-289`.
- `RE/🚀️offload/🟦️.ts:247`, `:257`, `:349`: upload and offer-preparation timeouts.
- `RE/🚀️offload/🟦️.ts:293`: incomplete remote output.
- `RE/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts:170`: any infrastructure failure from the execution.

Typical triggers, from the code paths: worker removed or restarted mid-action (section 1.4), upload timeout, worker 126 or 127 (toolchain or tool missing on worker), warden kill (137 or -9).

Fix: classify worker-restart and warden-kill as retry on another worker, not local fallback. Make 127 and 126 mark that worker unhealthy and reroute.

### 2.2 `unmapped-path` (3625): offload declined before sending

Producers in `RE/🚀️offload/🗺️paths/🟦️.ts`:
- Line 244: `--target` with a `.json` value.
- Line 257: `-o`, `--sysroot`, `--emit-dep-info`.
- Line 258: `--emit=...` with a value.
- Line 291: `CARGO_MANIFEST_DIR` not absolute.
- Line 298: source outside `CARGO_MANIFEST_DIR`.
- Line 316: no `--remap-path-prefix` covers the module directory.
- Line 317: no remap covers the working directory.
- Lines 381, 388: environment variable points into the checkout or generated area.
- Line 400: `CARGO_MANIFEST_PATH` mismatch.
- Line 411: dependency outside the checkout.
- Lines 423, 425: argument contains the cwd, or is an absolute path outside the system prefixes.

Trigger: any absolute path the compiler would record (module directories with no remap, `-o`, `--sysroot`, `--emit=...=`, environment values). The class breakdown lives in the `unmapped-path.<class>` counter files (`RE/🚀️offload/📊️counters/🟦️.ts:59-61`). Not read in this audit.

Fix: add virtual remaps for the working directory and each module directory at lines 316-317. Map `-o` and `--emit` outputs to virtual names instead of declining at 257-258. Map environment values through the existing virtual scheme instead of declining at 381 and 388.

### 2.3 `not-portable` (3698): offload declined, link or tool not portable

Producers:
- `RE/🚀️offload/🟦️.ts:238`: darwin link with unknown SDK.
- `RE/🚀️offload/🟦️.ts:240`: linker of the compiler unknown.
- `RE/🚀️offload/🟦️.ts:336`: tool not in `commandToolSourceV1`.
- `RE/🚀️offload/🟦️.ts:338`: shipped tool without a file.
- `RE/🚀️offload/🟦️.ts:340`: too many outputs.
- `RE/🚀️offload/🗺️paths/🟦️.ts:249-262`: `-L` search directories, `-l dylib=`, `-C link-arg=` with a host path.
- `RE/🚀️offload/🗺️paths/🟦️.ts:325`: native search directory inside a system prefix.
- `RE/🚀️offload/🗺️paths/🟦️.ts:375`: sources read that no worker receives.

Evidence: workers advertise different SDKs under one toolchain id. g1-m02 advertises `semio-sdk macosx27.2`, g1-m03 `macosx27.3`, g1-m15 `macosx27.2`, g1-server `macosx27.3`, all with `semio-toolchain 312cc5b2932fbb31`. A link may be declined when its SDK does not match.

Fix: include the SDK in the toolchain key, or pin linking to a matching SDK. Map `-L` and link arguments to virtual names instead of declining at 249-262.

### 2.4 `pin-failed` (676): a pinned machine failed

Producer: `RE/🚀️offload/🟦️.ts:71-75`. When a pin is set (`offloadPinV1`, environment), any of the pinned reasons (`no-idle-machine`, `no-compatible-worker`, `queue-timeout`, `infrastructure`, `incomplete-inputs`, `worker-policy`, ...) becomes `pin-failed` and falls back to local.

Pin source: workers advertise `semio-pin` = origin (`RE/🛰️sidecar/👷️agent/🟦️.ts`, `OFFLOAD_POLICY_V1.property.pin`). A pin that names a machine not registered, or busy, yields `pin-failed` for every unit.

Fix: when the pinned machine is absent, fall back to any eligible worker instead of local.

### 2.5 `no-compatible-worker` (783)

Producer: `RE/🚀️offload/🟦️.ts:243` (`eligibleFleetWorkersV1`). A unit needs a worker advertising every required property. Example: g1-m15 lacks `semio-rustc-target-x86_64-unknown-linux-gnu` and `x86_64-pc-windows-*`, which g1-m03 has.

Fix: advertise the rustc targets each machine can build, and let units queue when only a non-matching worker is available.

### 2.6 `local-slot` (56412), of which `fleet-idle` 9152

Producer: `RE/🚀️offload/🚦️admission/🟦️.ts:359`. When a local slot is free, the unit compiles locally (`local-slot`) unless it is expensive. `local-slot.fleet-idle` (9152) counts these decisions made while the fleet had idle capacity. `cheap` (38171) is by design.

Lever: lower the local-first preference when the fleet is idle (policy choice, see the ranked list).

## 3. Duplicate scheduler process 10503

- `ps`: PID 10503, PPID 1, started Dec 16 15:20 local, running `bun .../remote-execution/🛰️sidecar/... .ts scheduler`. PID 66330 has PPID 10503 and started Dec 17 15:14:53 local.
- `lsof -p 10503`: only `build-scheduler.log` file descriptors. No sockets, no ports, no IPC.
- `lsof -p 66330`: listens on `192.168.178.70:8980` and `:8981`, with ESTABLISHED worker connections.
- `build-scheduler.json` records pid 10503 (the supervisor), while the serving process is 66330.

Conclusion: 10503 is the supervisor (`RE/🛰️sidecar/🟦️.ts:156` and `:200` spawn the role child). Its sidecar root has exited, so nothing will stop it on shutdown, and it keeps respawning its child on exit. It is not a second scheduler and is not harming current registrations. The risks are an unowned restart loop, the liveness record pointing to the supervisor, and the shared log. Stopping it is a process action; it was not done here.

## 4. Ranked fixes to increase remote execution share

1. Stop code-change restarts from dropping workers. Debounce the restart, or hand off to the new scheduler with `resumeGraceSeconds` so workers reconnect and in-flight actions resume. (`RE/🛰️sidecar/🗓️scheduler/🟦️.ts`, `RE/🛰️sidecar/🟦️.ts:156,200`.) Removes most `infrastructure` and `operation-lost` fallbacks.
2. Fix the join blockers on the fleet: add the missing `Texts` key behind `loop-failed` (m06); fix the `policy.repositoryOwnedImages` and `buildOutputs` undefined in the fleet gate (m13); skip `._*` AppleDouble files in the roster reader; make host labels unique per origin (duplicates on m03, m07, m18, m19, m20); clear the m12 boot fault and the m01 and m12 replica catch-up.
3. Reclassify `infrastructure` by cause: worker restart and warden kill (137, -9) retry on another worker; 126 and 127 mark the worker unhealthy and reroute (`RE/🚀️offload/🩺️failure/🟦️.ts:73-74`, `RE/🚀️offload/🟦️.ts:286-289`).
4. Make the toolchain key include the SDK version (macosx27.2 vs 27.3 currently share `312cc5b2932fbb31`) so `not-portable` on link stops occurring for mismatched SDKs (`RE/🚀️offload/🟦️.ts:238`).
5. Map absolute paths instead of declining: working directory and module directories get virtual remaps (`RE/🚀️offload/🗺️paths/🟦️.ts:316-317`); `-o`, `--sysroot` and `--emit=...=` outputs get virtual names (`:257-258`); checkout-internal environment values get virtual names (`:381`, `:388`). Attacks `unmapped-path` (3625).
6. Pin only when the pinned machine is eligible; otherwise fall back to any eligible worker, not local (`RE/🚀️offload/🟦️.ts:71-75`). Attacks `pin-failed` (676).
7. Advertise rustc targets per machine honestly and queue units that need a target no idle worker has (`RE/🚀️offload/🟦️.ts:243`). Attacks `no-compatible-worker` (783).
8. Policy: when the fleet is idle, prefer remote over a free local slot for non-cheap units (`RE/🚀️offload/🚦️admission/🟦️.ts:359`). Attacks `local-slot.fleet-idle` (9152). This is a policy trade-off, so decide explicitly.
9. Ignore duplicate-host and silent workers in the offload candidate list until fixed, so fallbacks are not wasted on them.

## 5. Not verified in this audit

- Each non-joined machine's own `build-agent.log` (its join reason) was not read; it is on those machines.
- The per-class breakdown of `unmapped-path` in the counter files was not read.
- The `fellBack` total was reconciled from the reason sums, not from a per-attempt trace.
