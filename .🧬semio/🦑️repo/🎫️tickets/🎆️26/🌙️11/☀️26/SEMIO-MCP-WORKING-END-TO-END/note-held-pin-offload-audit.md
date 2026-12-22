# Held Note offload audit

For the active held describe run `20261221T040314202Z-77641-u4vbom`, a process inspection returned only the value of `SEMIO_OFFLOAD`: PIDs 77636, 77641, 77645, 77661 and 77662 all carried exactly `pin:g1-server`. These are outer describe, nested repo run and its door/kernel processes. Other environment values were not emitted. Component/Cargo processes had not yet started, so neither downstream propagation nor remote execution has been observed.

Source `buildModeEnvironment` spreads its incoming environment and adds only build mode. The component driver passes that environment to the native component pass, which passes it into Cargo and the registered compiler wrapper; the offload policy recognizes `pin:<origin>`. The mode is a legitimate placement preference under normal fleet admission; inspect the named variable only in actual spawned component/Cargo process and check the authenticated fleet unit/worker receipt or normal build logs to establish the eventual placement. Inheritance is not proof of successful offload.

A supported narrower selection if graph planning fails is `SEMIO_OFFLOAD=pin:g1-server repo run workspace:components --source=live --exclude-dependencies --output=stream -- describe note --profile prototype --facet model --snapshot-root /Users/ueli/.l/3f08/c/525062d012a8`. It still needs graph admission and a valid Original, selects the same held cut, and skips declared target dependencies, so use only after their owner receipts are independently current. Existing ticket evidence records that the direct script route refused absent its Original parent; no exact graph-free issued alternative is established. `describe` can also write semantic descriptor pairs as documented in `note-held-snapshot-describe.md`. No process, build, source or artifact was changed in this audit.

## Broad-run cancellation and narrower replan

The active wrapper’s own progress line explicitly advertises Ctrl+C. `ComponentsScript` documents SIGINT/SIGTERM cancellation. Use the existing owning terminal or exec session’s cancellation, then await the run’s terminal result and settlement; a separate scheduler ticket or shared graph/warden is not that ownership. At inspection the command ancestry was 77636 → 77641 → 77645 → 77661 → 77662 → 10413 → 13183, with the last process the Nx target. This read-only audit did not signal any process.

The broad run captured its planning snapshot in 39.5 seconds and reached a verified graph plan around 950 seconds; its logs show 1542 owners, a 5286 MB graph slice request with 2115 MB minimum and host capacity waits. A previous narrow run also entered the graph gate (3625 MB requested, 2048 MB minimum) and ultimately failed on changed source. `--source=live --exclude-dependencies` does not bypass graph admission. Its selected current graph may reuse matching verified selection or owner memos, but a different selection or live source changes identity; no exact hit or reliable duration is proven. Its omitted prerequisites remain a separate verification obligation.

## Narrow replay observation

For `20261221T043331402Z-35607-8cn9tr`, a named-variable-only inspection found `SEMIO_OFFLOAD=pin:g1-server` in PIDs 35607, 35618, 35662, 35666, 44237, 46370, 48352 and actual `ComponentsScript` PID 48403. No other environment values were emitted. The run log had reached the descriptor-emitter artifact shared-read stage. At observation no Cargo or compiler wrapper for this run and no `p2a4e9b` selection appeared; downstream pin propagation, worker placement and exact lane reuse remain unverified. No process or build was changed.

## Fleet content-store 507

The observed `Content store answered 507 (memo)` is the local offload owner’s remembered earlier refusal for an exact endpoint-and-instance hash. It is not necessarily a fresh server response at final link. Current policy expires it after 30000 ms; no memo or other file was removed.

Read-only `repo fleet status --section=cas` refused with a checkout/native CAS status-policy mismatch. `repo remote-cache status` reached and authenticated the configured server but reported its HTTP 200 status document malformed; its `bytes` and `maximumBytes` were null. Thus neither exact server usage/quota nor current server fullness was established. The fleet retention status was approximately 45 minutes old. Fleet hosts showed g1-server with 27.5 GB host free, which is not the remote content-store quota or proof that it owns the refusing endpoint.

The authored fleet control offers `repo fleet collect <cache-host> --what=content-store-unreferenced --dry-run` solely as a bounded unreferenced preview; it requires exactly one cache host and cannot be run as mutation. `--what=content-store --dry-run` previews the normal owner-side retention collector; dropping `--dry-run` requests its bounded collector subject to its own role, locks, pins and retention rules. Both issue signed fleet requests and were not invoked. Establish the exact refusing cache host before any such operation; a compiler worker pin is not itself proof of that host. `repo remote-cache gc` acts on the machine-local server store, not automatically on a remote endpoint.

The narrow replay had entered a second one-pass local component attempt after a failed first attempt and reported no fleet worker fitting its 6144 MB final at that moment. Host load, worker compatibility and space vary; this is not evidence that a different machine or manual quota override will succeed. No process, cache, source or artifact was changed.

## Identified content-store owner

The local repository-owned `.cache/f/cache-facts.json` contains nonsecret fleet publication metadata. At inspection its generation 13 publisher was `g1-server`, port 6094, with selected endpoint `http://192.168.178.70:6094`; the facts had been checked 4.8 seconds earlier. The actual unit-cache `offload-store-full.json` namespace hash matched exactly the selected endpoint and declared instance. Its timestamp was 76.3 seconds old, outside the 30-second authored memo window. The running ComponentsScript had no explicit cache endpoint, instance or CAS-root override. This binds the observed memo to the currently advertised publisher, subject to normal publication changes and the possibility that another refusal occurs later.

The cache sidecar creates the server host store using `hostCasRoot=casRootV1(environment)` and supplies that same root to its own signed fleet collector pickup. Thus the authored `repo fleet collect g1-server --what=content-store-unreferenced --dry-run` requests a bounded unreferenced-only preview from the advertised cache owner, subject to the live role’s identity, liveness and refusal checks. It is preview-only (maximum 10 seconds for lock and 50 seconds for scan under the current schema); it does not delete. `--what=content-store --dry-run` asks for the ordinary collector plan. Both dispatch signed requests and were not invoked. The facts resolver ordinarily rechecks its cached copy after 30 seconds; verify freshness and owner again when using the result. The exact quota/usage is still unavailable from the status interfaces noted above. No secret values were emitted.

## Alternate publisher and whole-component route

The current fleet cache facts identify one publisher (`g1-server`) and one endpoint candidate. The authored endpoint override exists, but this inspection established no second authenticated published cache, equivalent namespace or transferable content. An arbitrary endpoint substitution would not establish the needed content.

The declared `repo fleet run --on <worker|any> cargo build --configuration=prototype --target=wasm32-wasip2 --packages=<crate> --output=<directory> <workspace>` performs a managed remote Cargo operation and returns named Wasm through digest-verified content-store materialization. It uses that same content service for shipped inputs and returned artifacts, so its availability is not independent of a 507. Its source contract obtains a fleet replica cut, and explicit `retainedSource` is restricted to `dev process-matrix`, not Cargo build. A downloaded raw Wasm has no direct public route established into the normal model publisher with the held checkout, descriptor, actor and publication receipts. The generic fleet `run` similarly offers no established exact held-source component-model receipt delivered into the local publisher.

The existing held local component owner verifies the original checkout and snapshot, holds it, obtains source proof and exact plan/targets, and invokes the managed component lane and publication owner. A remote raw build or isolated Cargo output cannot be relabeled as its result. No alternate publisher, operation, machine or model was contacted or dispatched during this audit.

## Status contract comparison

The fleet CAS section failure is local to the native reader: `supports_workspace` compares four embedded policy source files (CAS schema, volume schema, workspace-scale schema and machine disk policy) byte-for-byte against the selected local checkout and refuses before reading CAS if any differ, are missing or cannot be read within the bound. The observed message proves that guard did not pass; it does not identify which file, whether the cause is stale native bytes or a source read issue, or any remote cache version. The native tests explicitly exercise the changed-policy refusal.

The remote-cache status reader independently signs `GET /status`, accepts HTTP 200, reads at most 4 MiB, decodes UTF-8/JSON and validates the closed `ServerStatus`. The `malformed` classification catches a bounded read, decoding, parsing or schema error, and the published client result suppresses the response body and exact failing member. The current source server produces the full status shape and has source-level producer/schema tests, but that does not prove which deployed implementation answered or why this response failed. The evidence does not establish one common version drift or either independent actionable source bug; the raw validated diagnostic would be required.

A read-only local `repo cache cas status --json` entered the JavaScript fallback and waited for a diagnostics-image lease; it was cancelled through its own terminal, exited 130 and released its leases. No collection, fix or deployment occurred.

## Fresh Note fix capture and publication

After the fix is on disk, the existing narrow Original route can select a new immutable cut with `SEMIO_FLEET_GRAPH=off SEMIO_OFFLOAD=pin:g1-server repo run workspace:components --source=live --exclude-dependencies --output=stream -- describe note --profile prototype --facet model --snapshot-sources`. In `driver-stages/🟦️.ts:217–233`, a prototype with live Original and no snapshot option compiles the live tree; `--snapshot-sources` asks the owner to prepare selected components and capture a managed checkout, then authenticate and build the resulting exact digest. `--snapshot-root` selects an already managed prior cut, which cannot contain a later fix. Verify the capture actually contains the fix and use its published receipt/digest for replay. `describe` uses the real warm model publisher, writing semantic pairs as necessary; model facet omits browser support and transpilation (`📋️contract/🟦️.ts:25–39`).

The graph-light `--exclude-dependencies` does not bypass graph slice admission, dependency preparation or Cargo owner checks. Previous narrow execution did perform a substantial graph-slice admission. At the 10:21 UTC sample `.cache/b/d` was absent and host free was 28,114,309,120 bytes, below the reported 27,890 MiB image birth by about 1.13 GB; the real owner remeasures and no birth success is implied. The previous Note lane `p2a4e9b` was physically absent in the mounted Rust lane directory, so exact lane reuse is unavailable in that sample. Other lanes or verified fleet unit cache may still be useful, but a matching managed source/recipe and custody admission must decide; a prior held cut and old publication cannot establish the new fix. No build, signal or non-ticket source edit was made.

## Fresh Note fix fleet and mounted capacity sample

At 10:51 UTC the owned `repo fleet status --section=hosts --origin=g1-server` reported g1-server offline with a 19,066-second-old host observation, while the scheduler source returned HTTP 503; the workers section for this origin returned no rows. Its old memory and disk figures therefore cannot establish current carrier compatibility or eligibility. Offload aggregates are historical and do not prove this final can be placed. No worker action was sent.

The local capacity sample had 4,644 MB available, floor 3,276 MB, effective headroom −4,411 MB and reachable 1,235 MB, with dependency ensure, graph service and four independent gateways holding their own grants. This does not currently establish local admission for the prior cold 6,144 MiB final. The earlier same-class Note final measured 4,813 MiB peak and 713 seconds; source/target identity and current admission remain authoritative.

Mounted Rust free was 10,989,015,040 bytes, Products free 2,740,899,840 bytes, dependencies free 18,803,240,960 bytes and host free 19,989,303,296 bytes. The earlier actual Note storage gate required 5,597 MiB (3,549 prediction plus 2,048 reserve): current Rust free exceeds that old threshold but does not reserve space or establish future host, product, source or worker admission. The retained qf3ff80 lane existed; previous Note lane p2a4e9b did not. No build, signal, cleanup or production edit was made.

## Fresh Note graph admission holders

At 10:54–10:55 UTC all eight sampled capacity-grant PIDs existed. Four `root:dev mcp stdio` serving gateways 48605, 48622, 48627 and 48631 were about 35 minutes old and each had an actual native stdio child and a distinct client parent. Worker-status PID 76891 was about 16 minutes old and retained its UI child. Graph-service PID 3371 was active for this run. The current Note `workspace:components` grant PID 2940 was in its exact owned 2911 → 2914 → 2939 → 2940 chain. `setup` PID 98619 was an independent sidecar-ready `repo tools setup all worker` chain with active worker PID 99051, not the finished dependency ensure or an orphan of our completed probe. None was established dead, idle-owned, or available for intervention.

The sampled host had 6,888 MB available, floor 3,276 MB, effective headroom 34 MB and reachable 3,762 MB. Graph-plan minimum 2,048 MB remained queued; these numbers change. No process, connection, grant, graph or build was stopped or altered.

## Note final worker witness

At 13:53 UTC the exact caller wrapper PID 30205 remained under Cargo PID 88425 for `semio_hub_note_component`; a named-only process environment read showed unit-cache root, lane `g` and 20 light slots, with no `SEMIO_OFFLOAD` variable observed. The component progress callback `fleetRunning` is `lightSlotsHeldV1` in the component driver. Thus `1 on the fleet` proves a caller-side light slot is held, not that a remote worker has claimed or started that exact final.

The authenticated fleet host status reported g1-server with a 19-second-old sample, idle remote-execution count 0 running/0 queued but host busy on load/CPU. A subsequent `repo remote-execution status` reached scheduler capabilities; g1-server worker was seen 2 seconds ago with running 0, not draining and headroom true. The same scheduler reported other aggregate executing/queued tasks without an exposed action-to-Note match. This does not prove that the Note final is queued, active elsewhere, or failed, and no destination is established. The exact scheduler operation ID/action matched to the wrapper, with `QUEUED` or `EXECUTING` and worker identity, would distinguish those states; no such identity-linked witness was available through inspected public status. No worker request, cancellation or process change was made.


## Active pinned descriptor concurrency

At 14:35 UTC `cargo` PID 57095 in q27dd60 was a child of the independently admitted `stage:model-passes` PID 41513 for held source `53643737002c`. Its stage grant was 1 CPU / 1536 MB. The parent had `CARGO_BUILD_JOBS=1`; Cargo had effective `CARGO_MAKEFLAGS=-j1` and `MAKEFLAGS=-j1` and inherited `SEMIO_OFFLOAD=pin:g1-server`. One current rustc wrapper was observed. The Cargo log showed cache misses in snapshot frame and extern identity; it was progressing.

The actual per-lane `.cache/b/r/m/u/x/offload.jsonl` proves this is remote work: g1-server completed multiple q27dd60 units, including `semio_framework_value_receiving`, `semio_framework_value_native_storage`, `semio_framework_value_shared_issuance` and `semio_framework_value_native_outcome`, with recorded total times 11.6, 7.0, 4.6 and 14.2 seconds. Earlier attempts lifted the pin on typed infrastructure or worker incompatibility and landed on g1-m08 or g1-m13. Pin is therefore a placement preference with existing bounded fallback, not proof every unit runs on that worker.

A future request for two Cargo jobs could overlap independent graph units and remote latency, but the stage still uses its real grant and individual unit growth/admission; neither actual concurrency nor time saving was measured for this source/descriptor. The active process cannot be safely retuned by changing its environment. A fresh held retry has startup and lane-selection costs, and no evidence here establishes it would complete sooner than the progressing run. No running work was changed or interrupted.


The job limit has two independent inputs. The actual Cargo environment names a real FIFO jobserver and the stage plan `{jobs:1, memoryMegabytes:0}`. Native build `🕸️units` planning reads that stage plan; `🎟️capacity/🧮️units/🟦️.ts` limits jobs by the larger of plan jobs and plan memory divided by unit memory. Thus this plan yields one initially even if `CARGO_BUILD_JOBS=2`. Native-build `🟦️.ts:1421–1452` leases planned compiler units and passes the actual parallelism to `openCargoJobPoolV1`; `🌱️growth/🟦️.ts:97–104` bounds it by the explicit positive `CARGO_BUILD_JOBS`, installs the `-j1` FIFO flags and removes that variable before spawning Cargo. Explicit positive job limits also mark the pool limited, so the existing dynamic growth controller is not started. Without that cap, the controller may grow the pool after obtaining its own real physical growth grant; the stage plan is not a permanent absolute cap on that separately admitted growth. No new admission or speedup was tested.


## Active Wasm pass worker witness, 15:38 UTC

Cargo PID 36859 is compiling held `53643737002c` with build directory p45b588 under run wjKKUIj. Its actual unit-cache lane environment is `g`, not p45b588. Direct Cargo children 43523, 44263 and 44286 were observed as wrappers and then appeared in `u/x/offload.jsonl` lane g as completed `semio_framework_value_derive_expansion` and two `serde_json` units on `semio-g1-server.fritz.box-26362`, with 21.98, 13.70 and 13.65 seconds elapsed respectively, including real input upload, worker execution and download timings. Several other units completed at that origin; individual nonportable build-script and mutation-derive declines were also recorded. The pass cargo log continued issuing units. These completed, PID-matched events prove actual work, rather than only caller light-slot occupancy.

The public remote-execution status was reachable; the same g1-server worker was seen three seconds ago with 3 running of 8, headroom true and not draining. Its cumulative refusal count 2 and scheduler executing 7 / queued 0 are aggregate observations and are not independently attributable to this exact pass. The final Note link had not yet been identified in these observations. No action, dispatch, stop, or build change was performed.


## Scheduler restart and observed recovery, 17:13 UTC

The public scheduler status identified its current start as `2026-12-21T17:07:30.950Z`, with g1-server worker identity `semio-g1-server.fritz.box-9305`, headroom true and a fresh heartbeat. Its restarted counters cannot be compared directly with the earlier process counters. Exact lane-g journal records show wrappers 38332, 38334 and 38336 each received typed infrastructure retry with pin lifted. DWG read 38332 then completed on g1-m18 at 17:13:14; DWG write 38334 and deflate examples 38336 reached bounded `infrastructure: deadline 30000 ms` local fallback at 17:13:17–18. Cargo subsequently emitted their warnings and advanced to compiling deflate-zlib. The previously lingered PIDs had exited by the sample; newer wrappers 44701 and 44730 remained active. This proves bounded retry and progress for these exact operations, not the fate of every operation affected by the restart. No process or build was altered.


## Note composition dependency, 18:06 UTC

Cargo PID 36859 child wrapper PID 33537 was compiling `semio_hub_note` as a library, not the later `semio_hub_note_component` final. Its exact lane-g event recorded `offload-retried`, `queue-timeout on g1-server, pin lifted` at timestamp 1797876271270. At this sample it was still alive and no later PID-matched worker claim, completion or fallback had been recorded. The owner retry function explicitly moves to distribute mode on a failed pin, bounded by its configured maximum rounds; a caller light slot is not a worker claim.

Public scheduler status reported g1-server worker `semio-g1-server.fritz.box-80292`, 0 running, headroom false, heartbeat five seconds old; aggregate 6 executing and 0 queued cannot identify this operation. The final component crate had not yet been announced. No process or build was changed.


## Final Note component began, 18:07 UTC

Cargo PID 36859 child wrapper PID 41816 is the new `semio_hub_note_component` cdylib; its named environment retains `SEMIO_OFFLOAD=pin:g1-server` and 15 light slots. At 52 seconds no PID-matched final worker claim, completion or failure had been recorded. The shared un-timestamped human progress file contains both historical and recent lines, so its crate-name-only lines do not establish this wrapper’s worker or state. Prior dependency wrapper PID 33537 completed on g1-m08 after its failed-pin retry: 146.6 seconds with 35.8 seconds worker execution and 151,535,444 output bytes returned. The final remained active; no action was taken.


## Final worker status and fallback, 18:24 UTC

The owner `readRemoteExecutionFleetLoadV1` returned a signed and schema-validated load table. Its tasks expose id, action prefix, stage, worker, requester and elapsed seconds, but no crate or PID; no observed task was old enough to match the approximately 17-minute final. The exact PID 41816 journal now records a first `queue-timeout on g1-server, pin lifted`, followed by a second `queue-timeout` for the queue after 84.3 seconds including upload. Its child PID 71308 was observed running the local `semio-build-scheduler rustc` admission path, without a rustc child at the sample. This establishes local fallback started, not local compiler admission or completion. No cancellation, signal or dispatch occurred.


## Final worker admission sample, 18:25 UTC

The signed scheduler load table reported g1-server free 4,691 MB (physical available 14,497 MB), g1-m18 2,461 MB, g1-m13 2,160 MB, g1-m11 2,015 MB, g1-m16 1,826 MB, and g1-m08 0 MB. These readings were fresh and the listed workers registered the matching `312cc5b2932fbb31` toolchain and wasm32-wasip2 target. `placementOperationRoomV1` and `placementHasHeadroomV1` require reported free less outstanding worker commitment to cover the action peak; the general headroom boolean only assures the smallest unit. None of these candidates had the 6,144–6,353 MB required at that moment. Physical available alone is not admissible capacity, and an explicit pin does not waive the capacity comparison.

The 32 GiB g1-server had more absolute physical memory but its host sample showed high CPU/load; it remains a plausible later candidate when its scheduler free rises, not a proven current fit. The 16 GiB workers are not automatically excluded by this sample merely because they match requester size, but their scheduler free was far below the peak. No dispatch, worker action or build change was made.


## Final retry placement and capacity accounting, 18:27 UTC

The existing owned rustc offload returns validated output into the local publisher; no separate whole-component remote publisher with exact held provenance was established. The schema declares a 3,600,000 ms pinned queue budget, but a unit classified beyond host uses the bounded dynamic claim path, which selects a 20-second baseline or a busy-worker window based on expected local drain (600 seconds), capped at 1,800 seconds. There is no identified supported caller switch that extends that exact path. Actual prior attempts produced typed queue timeouts and the local fallback exhausted its own memory wait.

The scheduler load producer computes `freeMegabytes` from the worker capacity ledger above its floor, excluding its own retained remote reservations once and accounting actual remote holds; the scheduler then subtracts still-unconsumed committed peaks. This explains why physical availability is not the reported spare, but the inspected public and signed mesh status did not expose a per-grant ledger, so no particular claimant or natural drain time can be proven. The peer status independently showed load about 94. Latest signed load table at 18:27:45 did not include g1-server; selected 16 GiB machines reported 1,007–2,746 MB scheduler spare, still below the final peak. No process, worker, grant, or source was modified.


## Broker-aware final placement

The physical-only local wait estimate could return zero while the exact unit’s admission broker would queue it, as seen in the real final: remote claim expired and the subsequent local parent-growth wait exhausted its 120-second limit. Both unit-cache wrapper owners now use the existing bounded, read-only `brokerHeadroomV1` probe for the exact compilation facts and forecast key after an unsuccessful remote claim. A broker `wait:true` selects the existing finite 600-second local-drain window; missing/false broker observations retain the prior physical-memory rule. The asynchronous observation is refreshed after each failed attempt, is cancellable, preserves the existing 20-second baseline, 1,800-second cap and retry behavior, and changes no admission budget or placement authority.

The language-neutral `headroom.json` fixture is validated against `headroom.schema.json`, and independently computed by SQLite. New vectors failed before implementation; after implementation, `repo tools exec --light bun -- test` for `🚛️beyond-host/🧪️tests/🟦️.ts` passed 15 tests / 108 assertions, including refresh, cancellation while a probe is pending, and successful remote retry despite adequate physical free memory. Bun transpiler parsed both wrapper entrypoints and both offload owners. The current held compiler closure predates these changes; a genuine authored source/closure adoption is still required for later retries.

Changed paths under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`:

- `⚡️caching/🦀️cargo/🗃️unit-cache/📜️core.ts`
- `⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts`
- `🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts`
- `🏗️build/🌐️remote-execution/🚀️offload/🚛️beyond-host/🟦️.ts`
- `🏗️build/🌐️remote-execution/🚀️offload/🚛️beyond-host/🧪️tests/🟦️.ts`
- `🏗️build/🌐️remote-execution/🚀️offload/🚛️beyond-host/🧪️tests/headroom.json`
- `🏗️build/🌐️remote-execution/🚀️offload/🚛️beyond-host/🧪️tests/headroom.schema.json`

A separate live replica extraction added imports of `🧹️gc/🎯️selected/🟦️.ts` to both wrapper twins, but the provider is absent from the live tree, checked retained cuts, and read-only peer worktrees g1-m08 and g1-server. The live seal cannot resolve it; no placeholder or custody bypass was introduced.


## Selected lane owner restoration

The missing selected-GC provider now implements the existing `plan|gc --root <dir> --lane <id>` dispatch with a closed parser, schema-defined bounded lane IDs, reserved-lane refusal and exact physical directory/metadata verification. A plan returns a conservative held/busy verdict; it refuses uncertain live markers and consults the existing compiler/open-file custody owner. A requested retirement is delegated solely to `removeIdleLaneV1`, which takes the claim, retains receipts and rechecks custody. No new deletion mechanism was added. Generic unselected cleanup remains on its pre-existing path.

The language-neutral operand fixture is independently checked with SQLite. The real isolated ticket-local fixture verifies absent/mismatched metadata, retained hold, read-only planning and owner-delegated retirement. Before implementation its test failed to import the missing provider; combined with the broker-aware wait tests, `repo tools exec --light bun -- test` passed 18 tests / 130 assertions. Direct light Bun import of the current unit-cache core succeeded. This does not itself prove a full authentic closure seal.

New files under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🎯️selected`:

- `🟦️.ts`
- `🧬️schema/🔣️.json`
- `🧪️tests/🔣️.json`
- `🧪️tests/🟦️.ts`


## Fixed closure final admission, 19:03 UTC

Final wrapper PID 58104 was active in sealed closure `a93e42db0f7814c5`, with `SEMIO_OFFLOAD=finals`. No PID-matched final completion or failure was recorded. Signed scheduler load showed g1-server with 6,225 MB scheduler free, 14,684 MB physical available, one of eight worker slots running and normal pressure; its declared wasm32-wasip2, aarch64 Darwin, toolchain `312cc5b2932fbb31` and linker `0fbcef956b2adb56` matched the expected carrier identities. The scheduler subtracts outstanding commitment from reported free: 6,225 MB cannot cover a 6,353 MB peak even before that subtraction; a 6,144 MB peak is not proven to fit after it. The exact action peak for this attempt was not independently recovered here.

The signed load task table had no crate or PID field; the sampled g1-server executing task was from requester g1-m15, not this host. Therefore the table did not establish a claim for PID 58104. The parent’s live queue countdown is a caller-side wait observation, not a worker claim. No scheduler or build mutation occurred.


## Final requeue semantics, 19:07 UTC

For wrapper PID 58104, `queue-timeout` with detail `requeue` is emitted by `🚀️offload/🔌️client/🟦️.ts` only after it has seen `EXECUTING` followed by `CACHE_CHECK` or `QUEUED`, and that requeue phase expires. This proves an operation was assigned before returning to queue; it does not prove which worker or why. The scheduler has distinct requeue paths for admission refusal, worker lost/replaced, worker abandonment, retryable failures and restart recovery. Its in-process event includes the reason, but the inspected signed load table carries operation/action prefix, requester, stage, worker and age only; the local offload journal records the unit-cache key, not the action digest, so the two cannot be tied exactly by these public records.

At 19:07:22 one g1-m14-requested operation was executing on g1-m10, but without an exact action-to-wrapper match it cannot be identified as the final. The g1-server load sample showed 8,858 MB reported spare, three worker tasks and no visible cooldown. Fleet-wide cumulative memory and queue-order refusals cannot be attributed to this operation. No scheduling mutation occurred.

The documented mesh `log` verb is not a scheduler action log: its closed policy contains replica service, worker-status, entry/mesh, replica state and build-agent tails only. Its owner `meshLogV1` reads only those configured files. It was not queried because it cannot provide the requested scheduler/worker requeue cause.


## Worker identity after third final requeue, 19:14 UTC

The public scheduler still reported start `2026-12-21T18:42:37.837Z`, the same scheduler process as the earlier 19:03 sample. Its currently registered g1-server worker name was `semio-g1-server.fritz.box-82185`, while the 19:03 sample was `semio-g1-server.fritz.box-13544`; a worker registration changed sometime between the samples. The available status does not establish when it changed, nor correlate it with the requester-g1-m14 operation f32f76a9/action a8e2d26979f6 sampled by the coordinator. It therefore does not prove that replacement caused that operation’s requeue.

The 19:14:37 signed load reported g1-server spare 8,466 MB, physical available 15,019 MB and no active cooldown; aggregate refusals memory 53 / queue-order 12 are fleet-wide. The separate public status and load reports gave different current worker-running counts, so the exact count cannot be assumed across those samples. No state was changed.


## Worker restart and drain owner

The fleet `agent` sidecar owns the remote worker and load reporter. The worker’s default registered name is hostname plus process PID. The launcher can start a successor when the watched implementation closure changes; a crashed child is restarted with bounded backoff. The agent also aborts its worker loop and rejoins when the scheduler endpoint changes or its compiler identity changes. A different registration name alone does not distinguish these causes.

For a planned code handover, the successor registers before the old process receives retirement; old agent drain stops new work and waits for active work, with the configured 3,900,000 ms drain bound. The scheduler reuses an identical name/origin registration; a new same-origin name causes an older active worker heard within 30 seconds to be marked draining, while an idle or longer-silent worker is dropped and any remaining action requeued. The language-neutral `scheduler/🧪️tests/🔁️replaced/🔣️.json` explicitly checks the 30-second boundary. The agent drain integration test `🛰️sidecar/🧪️tests/🚰️drain/🟦️.ts` covers completion reaching the requester while draining. These are source/test contracts, not evidence that the actual g1-server transition followed a planned handover or violated it. Public records inspected previously do not tie the final action’s requeue to a specific restart or heartbeat. No restart, signal, or remote mutation was performed.


## Beyond-host gate when a worker briefly fits

The existing final gate returned `final` immediately on a positive worker-fit observation, bypassing the broker-aware bounded beyond-host queue even when the exact local broker would wait. Both priority-final and expensive-final branches now return the existing `final-beyond-host` path when the unit is beyond host and its broker reports `wait`, whether or not a worker currently fits. Positive local admission or unknown broker keeps `final`; non-beyond-host, never, pin and fleet-required paths keep their prior behavior. The bounded wait, cancellation, capacity checks and worker authority are unchanged.

New schema-validated language-neutral `broker-final.json` vectors use SQLite as an independent decision oracle. They failed before the owner fix, then passed 25 assertions. The updated existing neutral gate vectors passed 117 assertions, the independent exhaustive Python gate model passed 16,309 assertions, and the combined new/beyond-host tests passed 16 tests / 132 assertions before the final schema assertion was added. All were `repo tools exec --light bun -- test` with exact test paths; no build was started. This changes live source, not a previously sealed running closure.

Changed under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload`:

- `🚦️admission/🟦️.ts`
- `🧪️tests/🚪️gate/🔣️.json`
- `🧪️tests/🚪️gate/🐍️.py`
- `🧪️tests/🚪️gate/broker-final.json`
- `🧪️tests/🚪️gate/broker-final.schema.json`
- `🧪️tests/🚪️gate/broker-final.test.ts`
