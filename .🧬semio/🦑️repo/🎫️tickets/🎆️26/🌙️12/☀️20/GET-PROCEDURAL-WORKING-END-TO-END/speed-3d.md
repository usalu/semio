# 🏎️ Speed analysis: generation3d, one parameter change (23 Dec)

Static reading of the live tree (stack A applied) and the stack B patches. **Nothing was built, run or measured.**

Markers: **[code]** read off the source; **[old]** an earlier measurement, on older builds; **[est]** my estimate, with what it rests on.

Path roots:
- `O` = `🧰️framework/🛍️products/💻️os/🔨️modules`
- `R` = `O/🔌️plugin/⚛️reactor/🔄️turn`, `W` = `O/🌊️flow/🧩️extensions/🕸️wasm`
- `B` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep`
- `G` = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any`
- `P` = `O/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime`

## Verdict

The suspicion holds in one form and fails in the other.

- **Fixed waits: not found on this path.** The hop effect has `delay_ms: 0` (`G/🧵️preview-eval/⏯️tool-run/🦀️.rs:415`). Worker and host yields are `MessageChannel` tasks (`O/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts:7-14`, `P/⏩️continuation-yield/🟦️.ts`). **[code]**
- **Many short turns that do almost nothing: yes.** A flow extension `evaluate` call advances **one cursor step per guest turn**. The reactor calls the extension once per turn (`R/🌀️poll-kernel-turn/🦀️.rs:58`), and `evaluate_invoke_json` makes a single `cursor.step` (`W/📥️request/🦀️.rs:386-410`). The request JSON is parsed with `source.step(1, …)` (`:265`). `tessellate` had the same shape and already loops up to 256 steps per turn (`B/📐️tessellate/🦀️.rs:152`); `evaluate` has no such loop. **[code]**

## Flow, host and extension path (shared with 2D)

Everything in this section applies to any app whose operators are contributed flow extensions.

### Which nodes re-run, and the cache

- Each tick builds an evaluation host, captures a tree snapshot and runs `compute_dirty_set` against the baseline; only changed nodes and what hangs off them are walked (`O/🌊️flow/🖥️host/🌳️host-evaluation-history/🧮️evaluation-steps-and-tree-building/🦀️.rs:110-148`, `G/🧵️preview-eval/⏱️tick-and-resolve/🦀️.rs:217`). **[code]**
- The result cache is keyed by content: `node_hash(kind, merged inputs)` (`O/🧠️neural/⚙️engine/🧱️model/🔏️hash-and-dirty-set/🦀️.rs:42`). Geometry inputs are handle strings, so "content" means handle identity. **[code]**
- Each evaluation opens an epoch and sweeps entries it did not touch (`…evaluation-steps…:125,142,148`). Going back to the previous slider value therefore looks like a recompute. **[code, consequence not run]**
- Tessellation is keyed by (handle, tolerance), so unchanged handles keep their meshes. **[code]**
- Invalidation of a retained extension job: the request carries `operator_version = registry:{generation};geometry:1;policy:1` (`tick-and-resolve:275-284`). **[code]**

Mesh Workbench, `amount` changed: `inset`, `extrude`, `analysis`, `toBrep` re-run, `box` does not (synapses in its `.dsl.semio`). Only `extrude` is previewed. That is 4 `evaluate` calls and 1 `tessellate`. **[code]**

### One extension call

| Step | Cost per call | Source |
|---|---|---|
| Host sends the request; all calls to one extension actor are serialised | queueing: a second node, and a cancel, wait behind the first | `P/🧩️module-loader/🟦️.ts:472` **[code]** |
| Parse request JSON (`inputJson`, `dependencyJson` as escaped strings) | one turn per token or escape; plain string runs are bulk | `W/📥️request/🦀️.rs:265`, `bulk_run` in the JSON grammar cursor **[code]** |
| Decode fields, look up the retained job (64 bytes of key per step), admit | tens of turns | `:16-29`, `:178-260` **[code]** |
| Run the operator job | one job step per turn | `W/🎫️evaluate-request-admission-and-drive/🦀️.rs` `evaluation_drive_original` **[code]** |
| Progress publication | after 256 units or 2 s, the call **returns** "working"; the app sends the whole request again | `:110-112,293` **[code]** |
| "Running" announcement for an operator without a stepped plan | returns at once, so one extra full round trip per such node | `:143`, `:293` **[code]** |
| Envelope encode | two passes over the value (measure, write), one item per step | `🧰️framework/🔨️modules/🎒️pack/🌱️value/🛫️encode/🫳️borrowed/📨️wire/🦀️.rs:68-97` **[code]** |

- The turns with nothing to deliver stay inside the worker: its drive polls again up to 512 times or until the 100 ms grant ends (`…/📨️message-handler/🟦️.ts:126-166`, `DEFAULT_SHARD_BUDGET`). So they cost guest time plus one `MessageChannel` task, not a main-thread round trip. **[code]**
- Turns per `evaluate` call: **300 to 2 000 [est]**, from request size (hundreds of bytes to a few KB, most of it escaped JSON) plus admission, job and encode steps.
- Time per such turn: **0.1 to 2 ms [est]**. The only data point is **[old]** 28 000 extension turns in 50 s (1.8 ms each) on a loaded host that shared the worker with a spinning guest (`../☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END/📓️hop-latency.md`).

### One answer going back into the app

- The host turns the answer into a command, cut into 4 096-byte pages (`🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🦀️.rs:6`), 2 turns per page (`P/🔁️turn-settle/🟦️.ts:44`), one crossing per page. **[code]**
- A whole app guest turn measured about **13 ms [old]** (`SHARD_TURN_GUEST_COST_MS`, 15 Sep, React, 3D).
- The reply is then folded one field per unit, inside a quiet slice of 8 ms per turn (`R/🌀️poll-kernel-turn/🦀️.rs:106-112`). **[code]**
- The same command may run the next wave inline if 2 ms of the 6 ms evaluation allowance is left (`O/🌊️flow/🖥️host/📥️evaluation-source/⏱️tick-budget/🦀️.rs:23,35`); otherwise a further tick command is needed. **[code]**

### Host scheduling summary

| Mechanism | Value | Wait or cap? |
|---|---|---|
| hop `DispatchAction` | `delay_ms: 0` | neither |
| worker drive yield | `MessageChannel`, every turn | task switch |
| quiet slice | 8 ms CPU | cap |
| flow tick budget | 6 ms CPU, 512 nodes | cap |
| crossing grant | 100 ms, 512 polls | cap |
| extension progress round | 256 units or 2 s | publication cadence |
| inbound request budget | 64 crossings without paid progress | failure bound |

A test (`O/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧪️tests/⏱️drive-yield-slice`) expects a time-sliced drive yield that the handler does not have yet: someone else's change in progress; it lowers yield overhead and is independent of the list below.

## (1) Stages of one parameter change

"Per step" is one inset step on Mesh Workbench. Times are **[est]** and are meant to show proportion; their sum is anchored to the **[old]** 5 s typical step under load.

| # | Stage | Runs per step | Data | Fixed wait | [est] |
|---|---|---|---|---|---|
|1|slider → per-widget coalescing lane → `nodeGraphEdit` (graph) or widget patch (inspection)|1|< 1 KB|none|30-80 ms (command pages at 13 ms a turn)|
|2|`pending_effects` wakes the `previewEval` run, which dispatches a tick|1+ (once more per level not run inline)|small|none|30-80 ms each|
|3|tick: build host, dirty set, evaluate up to the first extension node|1-4|document|none|10-50 ms each|
|4|`evaluate` calls (flow section)|4, plus 1 per announced call; sequential|0.5-3 KB request, small handle answer|none|**0.1-3 s each**|
|5|reply command → fold → partial refresh → inline continuation or next tick|one per answer|small|none|50-200 ms each|
|6|`tessellate`, issued only when **no** node is pending (`tick-and-resolve:257`)|1 per previewed handle|request ~200 B; answer = whole mesh|none|0.05-1 s|
|7|mesh answer back as command pages and retained receive|1|mesh, cap 8 MiB|none|small mesh ~100 ms; 500 KB ≈ 123 pages ≈ 246 turns ≈ 3 s|
|8|preview publication: `meshes_json` string in UI patches, partial refresh|1 per fold that changes it|mesh as JSON text|none|50-300 ms|
|9|renderer: `JSON.parse` per changed mesh (`…/🌐️World3dHost/🎨️mesh-render/🧱️mesh-parsing-and-residency/🟦️.ts:65,151`), typed arrays, edges, GPU upload|1|mesh|next frame|10-50 ms small mesh|

Copies of one mesh **[code path, sizes not measured]**: extension guest → worker clone → main thread → re-encoded into command pages → app guest reassembly → session store → `meshes_json` → UI patch pages → main thread → `JSON.parse` → `Float32Array` → GPU.

The first full evaluation (**[old]** 25.3 s, 7 nodes) is the same path for every node. **[est]**

Cache keeps unchanged nodes and meshes; rows 1, 2, 3, 5 and 8 are paid regardless of how small the change is.

## What stack A + B does to speed

Stack A (live): `evaluate` stays at one step per turn. Operators without a stepped plan run as one announced call: 1 turn of work plus 1 extra round trip.

Stack B replaces many single calls by one unit per turn, so turn counts grow with model size while the inter-turn cost stays:

| Patch | Unit per turn (from its notes or source) | Effect until change 1 lands |
|---|---|---|
|`186`|sweep, loft, pipe, thicken: one engine unit|turns ∝ faces|
|`187`|sew one face; heal one vertex|∝ faces, vertices|
|`188`, `193`|mass properties and measures: one face|∝ faces|
|`190b`-`192`, `195`-`197`|one stage, face, edge or row|∝ topology|
|`194`|placement: 64 copy slots, then one face or edge|a 100-face solid ≈ 400 turns ≈ 0.04-0.8 s instead of 1 turn **[est]**|
|`309`|STEP/GLB: one face or edge|∝ faces, import/export only|
|`189`|last publication unit grows with the result|no extra turns; quotes above 16 MiB can stall (`generation3d-next/GRANTS.md`)|
|`189b`|a writing direct call runs on a fork of the kernel (`copy_before_write`)|one copy ∝ session body per writing call; reads copy nothing|

B does remove the "running" round trip for operators that get a stepped plan. With change 1 in place B's small units are good (fine-grained cancel, many per turn). **Without it, B makes the editor slower.** Land change 1 first or together.

Refused or unfunded grants: in the `evaluate` path an unfunded step returns without progress and is retried on a later turn; I found no explicit refuse-and-re-request loop. The guessed kernel quotes in `GRANTS.md` can wait forever if a quote exceeds the issued grant; unmeasured.

## (2) Five changes with the largest expected gain

Gains are **[est]**.

| # | Change | Owner area | Expected gain | Risk |
|---|---|---|---|---|
|1|**Run many extension steps per turn.** Repeat the extension call while it progressed and `quiet_slice_open` holds, exactly like the restored-load loop (`R/🌀️poll-kernel-turn/🦀️.rs:63-67`), or loop inside `evaluate_invoke_json` as `tessellate` does; pass more than 1 unit to the request parser.|framework reactor turn and flow extension SDK (`R/🔌️extension-invocation-and-command-ingress`, `W/📥️request`)|largest: turn count of stage 4 down by 2 orders of magnitude; 50-80 % off a typical step, and it neutralises B's turn growth|grant and receipt accounting across repeated steps; cancel must still land within one slice; fairness between request slots|
|2|**Preview does not wait for the whole graph.** Tessellate a previewed node as soon as it has a handle, and evaluate the previewed upstream closure first.|generation3d `🧵️preview-eval`, flow host evaluation order|on Mesh Workbench `analysis` and `toBrep` leave the time-to-mesh: about 2 of 4 calls, 20-45 % to first new mesh|superseded handles and tessellations need release; status must still show pending nodes|
|3|**No "working"/"running" round trips that resend the request.** Publish progress without ending the call, or resume by job identity only (no `inputJson`), and announce "running" only for calls expected to be long.|flow extension SDK (`W/🎫️…-drive`), `evaluate_invocation`|one full hop (parse, 2 crossings, command, refresh) per announced node; 10-30 % on graphs with unplanned operators|a long blocking call must still show as computing|
|4|**Binary mesh lane.** Encode `MeshData` arrays as byte chunks (a page per step, not a number), hand them to the app and the renderer without the 4 096-byte command paging or JSON text.|`B/📐️tessellate`, pack borrowed encoder, command ingress, preview mesh table, World3dHost; build on stack B's `c4a` lane|grows with mesh size: seconds for meshes of hundreds of KB, little for the example|schema-first change across all twins; chunk custody and retirement|
|5|**One level = one app command.** Keep one evaluation host per session and let the reply command always dispatch the next level itself instead of arming a tick (now limited by the 2 ms reserve).|generation3d `🛠️preview-and-flow-eval-window-command-work`, flow host session|removes up to one command plus refresh per dependency level: 100-300 ms per level|the 8 ms interactive ceiling; needs a resumable fold|

### Overlap with the 2D lane (`speed-2d.md`): not proposed again

| 2D item | What 3D must do to opt in |
|---|---|
|C1 commands state what they touched|tick and reply routes are already partial (`chain_ui_scope`); declare `None`/partial on the 3D editor's pointer, hover and no-op commands, and skip the refresh when a reply changes neither status nor meshes|
|C2 preview, graph, catalogue kept by revision|key the preview payload (`meshes_json`, instances) by mesh handle set and show mode; graph and catalogue by document and registry revision|
|C3 scene page caching|none: meshes do not use drawing scene pages (change 4 is the 3D equivalent for bulk data)|
|C4 path reuse on repaint|none for 3D meshes; records are already retained by source string|
|C5 no whole-document clone per command|apply to the provisional overlay snapshot and the per-tick host build (change 5 depends on it)|

## (3) Measuring before and after

Counters that already exist:

| Counter | Where | Says |
|---|---|---|
|`performance` measures `semio.hop.worker.guest` with `actorId`, `eventKinds`, `drivePolls`, `driveStopped`, `commandPageBytes`|`🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📨️messages/🟦️.ts`|guest ms and turns (`1 + drivePolls`) per actor; an actor that received `request` events is an extension|
|`semio.hop.invoke`, `refresh.turn`, `refresh.apply`, `commit`, `arm`, `turn.decide`, `patch.install`, `patch.paint`, `mesh.decode`|`🧰️framework/🔨️modules/⏱️trace/🟦️.ts`, always armed|host and renderer stages; `mesh.decode` marks the new mesh|
|`preview_eval_ledger()`, `preview_eval_host_rebuilds()`, `preview_eval_serializations()`|`G/🧵️preview-eval/⏱️hop-pacing`|native laws only; not visible in the browser|
|`SEMIO_RUNTIME_DIAGNOSTICS` lines: `typed-operation continuation units=…`, guest memory `elapsed_us`|reactor|quiet units per turn|

| Change | Before / after |
|---|---|
|1|journey `speed-step`: `worker.guest/extension` `turns`, `totalMs`, `msPerTurn`. Target: turns per request from hundreds or thousands to under 20. Native: count caller turns for one `evaluate` request in the existing `W/🧪️tests` fixtures, oracle = same answer bytes.|
|2|`last mesh` against `wall`; today they end together, after it `last mesh` comes well before the last request.|
|3|`extension requests` (today more than 4 per step if calls are announced; target 4 evaluate + 1 tessellate) and `invoke/flowEvalResolve` count.|
|4|`worker.guest/app` `commandPageBytes`, `mesh.decode`, `patch.*`; run on a large mesh (the 16 384-gon prism of `GRANTS.md`), not only the example.|
|5|counts of `invoke/flowEvalTick` and `refresh.turn` per step.|

### Journey: `speed-journey-3d.patch` (not applied)

Existing hooks only: the matrix `verify` step, `page.probe` and the hop measures. `git apply --check` passes; it was **not** type-checked or run.

| Row | Steps | Prints |
|---|---|---|
|`speed-open`|open the example list, arm, pick Mesh Workbench, wait, report|first full evaluation|
|`speed-step`|open Mesh Workbench, wait, select the `amount` node, open inspection, arm, `ArrowRight` on the value slider, wait, report|one re-evaluation|

Output on stderr, labels in English and German: `settled`, `last mesh`, `wall`, `outside every span`, `extension requests`, then `stage  count  totalMs  maxMs  turns  msPerTurn  commandPageBytes`, sorted by total, with `worker.*` split into `/app` and `/extension` and `invoke`/`arm` split by action.

Files: `…/🧊️generation3d/🧪️tests/⏱️speed-open/{🟦️.ts,⏱️stages.ts}`, `…/⏱️speed-step/🟦️.ts`, two entries in `🔣️.json`, two rows in `🧮️matrix/🔣️.json`.

Limits to know before reading numbers:
- "Settled" = a `mesh.decode` after arming and 2 s without work. A single extension crossing longer than that, or an early decode of an unchanged mesh, ends the wait too soon; check `settled` and the request count.
- A row's steps share at most 60 s, so a first evaluation over about 23 s or a step over about 8 s prints `settled: false` with partial numbers.
- Spans overlap (refresh runs while the worker computes), so totals do not add up to `wall`.
- The measures are written in the page's main realm; if a build moves the shard client into a worker, `worker.*` rows will be missing.
- A suite law that pins the list of journey rows may need the two ids.

## Certain and guessed

**Certain (read from code):** no timer delay on the hop path; one `evaluate` cursor step per extension turn, with the parser given one unit; `tessellate` loops 256; tessellation waits for all pending nodes; progress and "running" replies end the call and the request is sent again; calls to one extension actor are serialised; answers travel as 4 096-byte command pages; B's one-unit-per-turn patches.

**Guessed:** turns per call, ms per extension turn, every time in the stage table, all gains. The first `speed-step` run settles the first two; if `worker.guest/extension` is not the dominant row, change 1 is not the first thing to do.

**Not traced:** the mesh operators' job granularity per face; how the announcement behaves for each Mesh Workbench operator; whether a shell skips rendering for an unchanged partial scope; the wgpu target.

## Correction (patch 402)

- A "working"/"running" reply does not resend inputs: follow-ups use `resume: true` with empty `inputJson`/`dependencyJson`. The cost of change 3 is the extra round trips from announcing every whole call; `402` stops announcing brief ones.
