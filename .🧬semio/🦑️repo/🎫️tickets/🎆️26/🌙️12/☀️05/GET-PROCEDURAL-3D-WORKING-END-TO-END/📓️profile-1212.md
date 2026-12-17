# Profile 2026-12-12: where the 30 s of the default example go, and the fix list for under 3 s

Build measured: the one served on 6018 (latest, not rebuilt). One headless chromium at a time, `--js-flags=--max-old-space-size=1024`, `timeout 300`, closed after each run. t0 = click on the artifact panel (8 s after panel visible). Raw data: `T/🗑️generated/profile-1212/{run1..run5,diag1,ops1}` (`hop.json` crossings, `windows.json` CPU profiles per window, `ops.txt`, `diag.txt`). Probes written (inputs, keep): `T/g3d-profile-1212.ts` (raw-CDP CPU profile of the page and every dedicated worker in rotating windows, plus a log of every page<->worker crossing with effect tags, extension capability, request/respond), `T/g3d-diag-1212.ts`, `T/g3d-ops-1212.ts` (per typed operation and per second guest busy/more-work sources), `T/g3d-profile-selftest.ts` (proves the worker profiler samples a busy worker).

## 1. Verdict in one paragraph

The system is guest-CPU bound, not latency bound. The one busy shard worker (the one hosting the procedural guest; it is the same worker that answers the brep/math `request` turns) is 94 to 97 percent busy the whole time, including after all 7 nodes are Evaluated; the page-to-worker round trips and the extension compute are small. The extension kernels answer in 10 to 120 ms. What costs 25 s is the guest's own handling around each extension answer: about 16 `flowEvalTick` dispatches plus the resolve folds for 5 hops (about 2 to 3 s of wasm each), a 10 s share of near-empty "extension_invocation" more-work turns, and then it never stops (the chain keeps ticking after all nodes are Evaluated). A release build alone cannot reach 3 s; the number of expensive ticks and the per-turn spin must drop.

## 2. Measured breakdown

### 2.1 Hop timeline (run1/run4, default example, times from t0)

| event | t (s) | note |
| --- | --- | --- |
| invoke-extension math evaluate + brep evaluate emitted | 2.8 to 3.75 | request TX to the extension actors 130 ms after the effect reaches the page; second request 250 ms after the first (serialized) |
| answers (math 46 ms, brep 45 ms guest time) | 3.92 / 4.18 | the kernel compute is not the cost |
| next effect (brep evaluate) | 11.4 to 12.45 | 8 s after the answer |
| next | 16.7 to 17.9 (5.3 s after the answer) |
| next | 21.9 to 24.2 |
| tessellate x2 | 28.8 to 31.1, answers in 35 to 120 ms |
| all 7 Evaluated | 29.1 to 31.9 |

Per hop: extension side = effect-to-request 0.13 to 0.19 s + compute 0.01 to 0.12 s + answer-to-guest about 0.05 s, about 0.3 s. Guest side between answer and the next effect = 5 to 8 s. Over 5 hops the extension share is under 2 s of 30 s.

### 2.2 What the guest worker does (ops1, 45 s window, guest `elapsed_us` lines)

| phase | seconds of t0..t+32 | guest busy | what |
| --- | --- | --- | --- |
| heavy silent typed ops (`flowEvalTick` / `flowEvalResolve`) | 16 | 14.2 s | about 100 turns/s, each the whole 8 ms quiet slice (9.3 ms), 1 000+ silent units per turn |
| "extension_invocation" more-work spin | 16 | 10.6 s | 12 081 turns (about 1 000 turns/s, 0.55 ms busy each, `fuel=11`), only source in the list is `extension_invocation`, effects none |
| total | 32 | 24.8 s | idle share of the worker about 5 percent |

After full evaluation (t+32 to t+45) the same pattern continues: 8.2 s heavy ops plus 2.4 s spin in 13 s. Typed operations in `ops.txt`: ids 512 (resolve 2.7 to 4.5), 576 (tick 5.0 to 7.6), 640 (resolve 10.9 to 13.7), 704 (resolve 15.5 to 17.9), 705 (tick 17.9 to 21.1), 768, 832, ... 1280. Each op is 1.8 to 3.2 s and about 800 to 1 400 trace lines (a line per power-of-two silent streak of at least 64 units), so each op is on the order of 100k units. The unit work is not data volume: every extension answer is at most 3.8 KB, every request at most 1.4 KB. It is fixed per-op overhead of the retained-stock fold machinery.

Tick count: 22 `dispatch-action flowEvalTick delayMs=0` effects by t+40 (16 before the graph is complete) for a 5-hop evaluation; the arg size alternates 64 B and 53 B. `dispatch-to-ingress` latency is under 50 ms except when the previous op still owns the actor ingress (1.5 s and 4.2 s waits at t+23 and t+24.5), i.e. ticks queue behind ticks.

### 2.3 CPU profile of that worker (run3, two 15.5 s windows, V8 sampling at 1 ms)

| share of worker time | where |
| --- | --- |
| 63 % | `wasm-function[N]` of `semio_hub_procedural_component.core.wasm` (names are stripped; the served module has no name section, code section 216 MB) |
| 24.5 % | jco canon/async glue in `semio_hub_procedural_component.js`: `_lowerImportBackwardsCompat` 5.5 %, `AsyncTask` 4.2 %, `createSubtask` 2.4 %, `_withGlobalCurrentTaskMeta` 2.4 %, `clearCurrentTask`, `createNewCurrentTask`, `Waitable`, `_trampoline23/49` |
| 2.8 % | `now` (wasi clocks shim `preview2-shim/clocks.js` plus native `performance.now`): the guest reads the clock constantly |
| 4.7 % | idle |
| 1.5 % | GC |
| 1 % | shard-worker.js, bridge.js |

The hot wasm functions are flat (top function 1.6 %, `wasm-function[83189]`, `[609378]`, `[610218]`, `[596842]`, `[1985]`, `[609356]`, `[8275]`, `[1767]`); with no names they cannot be mapped to source. The other 3 shard workers and the store worker are 100 % idle. The pool of 4 is irrelevant: one worker does all the work.

### 2.4 Page main thread (run2/run3)

About 50 percent busy and flat during and after evaluation. The largest single consumer is the page-side flow wasm host (`flow_core_bg.wasm`, `FlowProgramFeature::step`, `flow_core.js getDataViewMemory0/__wbg_call/__wbindgen_number_get`, `host/🟨️.js pollTurn/step/decodeJsonOutput`): `createFlowHost` `pump` keeps re-scheduling `step` (alternating `setTimeout(0)` and a MessageChannel post, `createFlowPumpScheduler`) for as long as `state.pending.size > 0`, and one request stays pending forever. That is the source of the 8-byte "scheduling pings": 17 000 per second constant, also at rest (counts: 148k by t+6, 573k by t+32, 738k by t+43). They are page-side flow host rounds, not the guest/worker yield loop. The worker has its own `driveYield` MessageChannel post per guest poll (up to 512 per crossing).

### 2.5 Things ruled out

- Per-invocation wasm instantiation: no. Actors are activated once (`activate` happens before t0; no activate crossings during evaluation); `ensureRequestActor` is per handle; the brep guest answers in 45 ms.
- Timers or backoff in the extension path: none in `dispatchInvokeExtensionEffect` / `driveInboundRequest` (`INBOUND_REQUEST_TURN_BUDGET=64` is a turn cap, not a sleep). The only sleeps are `COMMAND_CONTINUATION_*` in `🚚️handle-turn-drive` (25 to 250 ms), which apply only after 15 s without an observable result.
- Page to worker data volume: small (all payloads under 4 KB; see 2.2).
- Epoch-deadline in this path: not observed.

## 3. Root causes

R1. Every extension answer costs 2 to 3 expensive guest operations (resolve fold plus one or two ticks, 2 to 3 s each in wasm), for about 5 to 8 s per hop. 16 ticks for 5 hops. The tick path is a cold re-evaluation of the whole window each time (`evaluate_tick_with_seeds`: `host_with_session` rebuild from the host snapshot, `tick_cold_with_seeds`, `node_census_digest(session.status_json())` twice, `preview_eval_publication_for`, `close_host`) and the run job itself rebuilds `status_json()`, `eval_json()` and parses them (`observe_preview_eval`) on every step.

R2. The evaluation chain does not stop. After all 7 nodes are Evaluated the guest still runs tick/resolve operations back to back (ops 896 to 1280 between t+31 and t+45) at the same cost; the guest stays 97 % busy forever. Re-arm comes from `PreviewEvalRunJob::step_value` (`PreviewEvalHop::Dispatch` -> `port.dispatch(tick_effect)`) and the owed logic (`window_tick_owed`, `restart_owed`).

R3. `extension_invocation` is reported as more-work although nothing is runnable. `settle_turn_work` sets `extension_invocation_pending = RETAINED_EXTENSION_INVOCATIONS any Some || original_receiving::response_pending() || intent_pending() || forms::pending()`; the sources list during all spin phases is exactly `["extension_invocation"]` (or with `command_ingress`), turns are 0.4 to 0.55 ms with `fuel=11` and no effect. This is 12 081 turns and 10.6 s busy before the graph is complete, and it persists in the idle state.

R4. Fixed per-turn cost: each guest poll goes through the jco async trampoline (about 24 % of worker time) plus the clock reads (3 %), then a MessageChannel macrotask (`driveYield`) in the worker drive loop. At 1 000 turns per second this is the whole cost of R3.

R5. Silent typed-operation units are not parked: `plugin_continue_typed_operations` parks only when a unit is quiet AND `awaiting` is set AND the slice is open (`TYPED_OPERATION_IDLE_PARK_STREAK=64`). The ops here are "quiet" in output but spend real ledger stock, so they run the whole 8 ms slice each turn, and the streaks print at 1 024 to 2 048. This is consistent with "real fold work", not a wait.

R6. Build profile: the procedural/flow hub components are `lean` under `prototype` = `component-lean` (opt-level `s`, lto off, per the profile schema) with debug-assertions and overflow checks on. Constant factor only.

R7. Page: flow host pump spin (2.4) and `serializePerActor` serialization of the two invokes of one turn (2.1: 250 and 330 ms second-request lag), plus 130 to 190 ms from effect arrival to request TX per hop (page main thread contention).

## 4. Prioritized fix list (all need one rebuild; none edited here)

Savings are estimated against the measured 24.8 s guest CPU in t+0..32 and a 30 s end-to-end.

| # | fix | exact place | expected effect |
| --- | --- | --- | --- |
| 0 | Profiling build with function names so P1/P2 can be attributed. Keep the `name` section for the procedural and flow hub components (profile `component-lean`: do not strip; transpile step must keep the custom `name` section). Then rerun `T/g3d-profile-1212.ts` once. | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json` (settings `component-lean`) and the wasm transpile stage | no saving; turns the next step from hypothesis to function-level fact. Cheapest first step; do it in the same rebuild |
| 1 | Do not report `extension_invocation` more-work unless something is runnable: split `extension_invocation_pending` into runnable (a retained invocation whose `step` can advance, an `original_receiving` response/intent/forms owner that can make progress) and awaiting-host (return `Idle`, rely on the host event to wake). Law: a guest that has only a parked invocation or reply owner answers `Idle` and a native test `a_parked_extension_invocation_is_idle` counts zero turns in 1 000 polls. | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🔦️more-work-sources-and-tracing/🦀️.rs::settle_turn_work`, predicates `RETAINED_EXTENSION_INVOCATIONS` (`🔌️extension-invocation-and-command-ingress/🦀️.rs`), `original_receiving::response_pending/intent_pending` (`📥️receiving/🦀️.rs` lines 99 and 140), `forms::pending` (`📥️receiving/forms.rs:82`) | removes about 10.6 s of busy worker (12 k turns) before completion and the idle spin of 2.4 s per 13 s after it; also removes the 17k-turn crossing flood |
| 2 | Make the tick chain terminate and not duplicate. (a) After `PreviewEvalHop::Settled` no further `flowEvalTick`/`flowEvalResolve` may be dispatched until the document, roster or an answer moves (law: after the last answer, at most one tick; zero dispatches for 5 s once all nodes are Evaluated). (b) Coalesce: the resolve fold of an answer must continue the chain inline (`continue_inline`) instead of dispatching a tick; target is one tick per hop, 5 ticks instead of 16. Find who re-arms in idle with a diag line in `step_value` printing `hop`, `owed`, `restart_owed`, `session.window_tick_owed`. | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/⏯️tool-run/🦀️.rs` (`step_value` lines 649 to 735, owed logic 421 to 475, `next_preview_eval_hop`), `🌊️flow/🖥️host/⏱️eval-session/🔒️window-tick-latch/🦀️.rs:52` (`window_tick_owed`), `🧵️preview-eval/⏱️tick-and-resolve/🦀️.rs::finish_tick` (`note_window_tick_outcome`, `may_rearm`) | idle: back to about 0 percent guest CPU; during evaluation 16 to 5 ticks saves about 8 to 10 s |
| 3 | Make a tick and a resolve cheap: incremental instead of cold. Keep the evaluation host warm across ticks; cache `status_json()`, `eval_json()` and `node_census_digest` keyed by a session revision counter and recompute only when the revision moved; make `observe_preview_eval` in the run job run only when the revision moved (it currently serializes and parses the whole status per step). Resolve fold: the receiver is already linear (24 units per entry); the remaining per-op fixed cost needs the names build (fix 0) to attribute. Target per tick under 100 ms. | `🧵️preview-eval/⏱️tick-and-resolve/🦀️.rs::evaluate_tick_with_seeds`, `node_census_digest`, `preview_eval_publication_for`; `⏯️tool-run/🦀️.rs::step_value` (`observe_preview_eval(session.status_json(), session.eval_json(), ...)`); `🌊️flow/🖥️host/🌳️host-evaluation-history/🧮️evaluation-steps-and-tree-building/🦀️.rs::evaluate_cold_step_with_seeds`; `semio_os_flow::FlowEvaluationReplyReceiver` | the main lever: tick 2.5 s to under 0.2 s over 16 to 5 ticks takes the ops from 14 s to under 2 s |
| 4 | Park silent typed-operation units that make no ledger progress and would spend the next slice anyway: report `awaiting` for the typed operation's receive stage and for the resolve step that has no reply page, so `plugin_continue_typed_operations` parks after 64 quiet units. Cap the slice a silent unit burst may hold to 1 ms (co-resident extension actor turns, `request` answers, were delayed 130 to 250 ms behind 8 ms slices). | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs` (`plugin_continue_typed_operations`, `TYPED_OPERATION_IDLE_PARK_STREAK`, `silent_typed_operation_output`), `🔌️plugin/⚛️reactor/🔄️turn/🌀️poll-kernel-turn/🦀️.rs` (typed-operation loop), `✏️editor/🛠️preview-and-flow-eval-window-command-work/🦀️.rs::step` | latency of the extension answers, stable busy share |
| 5 | Cut the per-poll fixed cost: let the guest run turns until its 8 to 50 ms wall slice is spent or something is carried (the worker drive already allows 512 polls per crossing), and yield to the event loop by time (every 2 to 4 ms), not on every poll. Read the clock once per slice. | worker: `🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/📨️message-handler/🟦️.ts` (drive loop, `await driveYield()` per poll), `🔌️actor-loading-and-replies/🟦️.ts` (`driveYield`); guest clock: `semio_plugin_actor_host::now_ms`, `semio_framework_job::default_now_us` | about 25 to 30 percent of the remaining worker time (jco trampolines and clocks) |
| 6 | Build mode: serve the procedural and flow hub components and the brep/math extensions with the `release-wasm` setting (thin lto) and debug-assertions and overflow-checks off (`G3D_NATIVE_BUILD_MODE=release`); component link `prototype.lean` currently picks `component-lean` (lto off). | profile schema `componentLinks.prototype.lean`, settings `component-lean` and `release-wasm` | 1.5 to 2.5x on the 63 percent wasm share; do together with 1 to 3, never alone |
| 7 | Page: stop the flow host pump spin. When `pollExact()` returned length 0 and `state.pending` is non-empty, reschedule with `setTimeout(step, 8)` (or park until a message arrives), never `MessageChannel` round after round; find the request that is held open forever (a session-lifetime or subscribe style request) and exclude it from `state.pending.size`. Create `budget()` BigInts only when polling. | `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🖥️host/🏃️runtime/🟨️.js` (`createFlowHost` `pump`/`step`, `createFlowPumpScheduler`) | page main thread about 20 points free, 17 000 pings per second to under 200, effect-to-request latency 130 to 190 ms drops |
| 8 | Run the two invokes of one turn concurrently and serialize only the answer delivery: `serializePerActor(requesterActorKey, ...)` currently wraps invoke plus complete. | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔌️extension-runtime/🟦️.ts::dispatchInvokeExtensionEffect` | 250 to 330 ms on the first and the tessellate pair, about 0.6 s total |
| 9 | Minor: `SHARD_TURN_DRIVE_STEP_CEILING=512` ends each spin drive with a carried-nothing crossing (4 crossings per second of 0.2 s); with fix 1 these disappear. | `🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts:56` | none after fix 1 |

## 5. Does this reach under 3 s?

Budget at the measured guest CPU of 24.8 s over 32 s: fix 1 removes the spin (10.6 s), leaving 14 s of heavy ops. Fix 2 (5 ticks instead of 16, no idle chain) leaves about 5 s of ops. Fix 3 (cheap incremental tick and resolve, under 0.2 s each) leaves under 1.5 s. Fix 5 and 6 take 25 to 50 percent off whatever remains. Extension side stays about 1.5 s (5 hops x 0.3 s) and drops to about 0.9 s with fixes 7 and 8. Expected full evaluation about 2.5 to 3.5 s; fix 3 is the deciding one and its size can only be confirmed with fix 0 (names). Without fix 3 the realistic floor from 1, 2, 5, 6 is about 6 to 9 s.

## 6. Not established / suggested one-rebuild diagnostics

- Which wasm functions dominate a tick (no names). Fix 0 answers this.
- Which of `RETAINED_EXTENSION_INVOCATIONS`, `response_pending`, `intent_pending`, `forms::pending` is the true source of the spin and why it is true at rest. Add to the existing `[TRACE] reactor more-work` line the four booleans (diagnostics-gated).
- Why `flowEvalTick`/`flowEvalResolve` keep being dispatched after all nodes are Evaluated (fix 2 diag line).
- Which request is held open in the page flow host forever (log `requestedOperation` of the oldest `state.pending` entry when the pump has spun 1 000 rounds).

## 7. Housekeeping

No product source edited. Chromium instances were closed after every run (0 playwright processes left). Journeys had finished (`done` in `T/🗑️generated/journeys-all.status`) before the first browser was launched.
