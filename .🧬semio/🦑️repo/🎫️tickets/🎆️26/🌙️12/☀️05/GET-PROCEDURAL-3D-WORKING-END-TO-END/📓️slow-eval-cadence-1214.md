# 🐢️ Slow Evaluation Cadence After an Example Switch (2026-12-14, 17:50)

## The Stall Is Gone; It Is Slow Now

The build activated at 17:41 with all four guests. `g3d-example-switch.ts mesh-workbench 25` now progresses, at about 4 to 5 s per node:

```
t+4.5s  MeshBox Computing, InsetMeshFaces..FacetedBRep Queued
t+8.7s  MeshBox Evaluated, InsetMeshFaces Computing
t+13.5s InsetMeshFaces Evaluated, ExtrudeMeshFaces Computing
t+22.6s ExtrudeMeshFaces Evaluated, AnalyzeMesh Computing
```

The default example (Hexagonal Mushroom Column) evaluates all 7 nodes in about 2 s.

## Evidence

Sources: `🗑️generated/profile-switch/hop.json` (page-side worker crossings, `g3d-profile-1212.ts` with `SWITCH="Mesh Workbench"`) and `🗑️generated/example-switch-diag.log` (worker console traces, `G3D_DIAG=1`).

- **Single worker.** Worker 2 hosts both `procedural#1` and `flow-extension-brep#request`. The math worker is idle.
- **Brep is fast.** Each brep request is answered in one crossing of about 10 to 50 ms (`respond`, `idle`).
- **Brep requests are far apart.** They come about 3.7 s apart: t=3.0 s, then t=6.74 s and t=7.31 s.
- **Between brep requests, `procedural#1` repeats a fixed cycle:**
  - Two 511-poll drives (`stop=steps`), each about 55 ms of guest time at `fuel` of about 11, so roughly 1,000 turns that do nothing.
  - Then one turn carrying three `send-message` effects (5, 24 and about 107 bytes).
  - The whole cycle takes about 120 ms.
  - Reactor more-work sources: `extension_invocation`, about 85 % of turns.
  - The silent gate is mostly `worker:pump-moved-nothing`.
- **Profile:** the procedural worker is about 80 to 90 % busy (wasm about 5.5 s per 10 s window), yet `fuel` per drive is about 11.
- **Typed ops:** `flowEvalTick` and `flowEvalResolve` run only in bursts, about every 0.6 to 1 s (`op 448 'flowEvalTick'`, `op 384/320 'flowEvalResolve'`).

## Hypotheses to Settle

1. **The extension-invocation lane never parks.** `extension_invocation_pending` in `🔌️plugin/⚛️reactor/🔄️turn/🔦️more-work-sources-and-tracing/🦀️.rs:179` ORs four signals:
   - `retained_extension_invocation_runnable`
   - `original_receiving::response_runnable`
   - `original_receiving::intent_pending`
   - `forms::pending`

   Each parks by `typed_input_epoch`. If any of them is true without moving, the reactor answers `more-work` forever. `intent_pending` and `forms::pending` have no park gate, which makes them suspects. The drive then burns about 8,000 turns/s and keeps the worker busy, so ticks and messages queue behind it.
2. **The three-message cycle is a periodic status or progress broadcast.** Whatever it is, the real evaluation work happens in only a small slice of each cycle.

## Root Cause (static analysis; not yet confirmed in the browser)

The spin turns carry no event, no typed-op line and move no retained heap, yet `extension_invocation` stays armed. `extension_invocation_pending` ORs four signals; two of them, `original_receiving::intent_pending()` and `forms::pending()`, had no epoch park gate, and the two gated rings (`RETAINED_EXTENSION_INVOCATIONS`, `RESPONSES`) could never park for a second reason:

1. Ring steps run in `advance_original_receiving`, after `note_input()`'s baseline (`original_work`) and before the typed drive's quiet-charge read. Whatever a ring step is charged therefore counted as turn work in `moved = typed_turn_moved(spent, quiet, start, ..)`, and `if moved { runtime.note_input() }` bumped `typed_input_epoch`. A `ParkGate` parks at an epoch and unparks as soon as the epoch changes, so a ring that parked in one turn was unparked by that very turn's own bookkeeping charge: it never stayed parked, and `settle_turn_work` answered `MoreWork` with source `extension_invocation` (8 000 turns/s, ~0.1 ms each). This is the ring twin of the typed-operation bug fixed in `📓️typed-spin-wake-1214.md`.
2. The ring step verdicts compared `fuel_remaining()` exactly (`(fuel, progress, shape) != before`), so the 1-unit lifecycle minimum charge on a no-op step counted as movement and reset the gate's idle lap (`ParkGate::record(moved=true)`).
3. `INTENTS` and `STAGED_EVENTS` had no gate at all: a retained owner that waits on the host (`handle_intent_frame` answering `Ok(None)` while a resume is in flight, a staged form waiting for `PATCHES.can_begin`, or an owner whose witness identity no longer matches and is never selected) kept `intent_pending()`/`forms::pending()` true for ever.

Which of the three armed the spin in the captured run cannot be told from the traces (no probe was added, to save a 2.5 h wasm rebuild); all three are the same defect class and are fixed together.

The ~4 s per node is the consequence, not a second bug: the spinning drive (two 511-poll crossings, ~110 ms) is the only thing between host round trips. A command page (the three `send-message` effects of 5, 24 and ~107 B are the Shell exchange frames of that command page, not the flow eval tick/resolve chain) arrives only after the spin drives finish, so every chain hop (resolve, tick, invoke; 4 to 5 hops per node at ~850 ms) is paced by a throttled round trip. With the ring parked, a crossing answers `Idle`/`AwaitingInput` after a few polls and the next page is taken immediately.

## Fix

- `settle_ring_step` (`🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs`): one verdict for every retained-owner ring step. Movement is the owner's own verdict (output, error, stock or shape change) or fuel beyond the lifecycle minimum charge; a step that moved nothing hands its charged work to the quiet ledger (`QUIET_TYPED_OPERATION_WORK`) so the turn does not count it as input.
- `poll_kernel_turn` clears the quiet ledger at turn entry instead of just before the typed drive, so ring charges survive until `typed_turn_moved(spent, quiet, ..)`.
- Extension invocation, response, intent and staged-form rings all use `settle_ring_step` with stock+shape comparison and record into their `ParkGate`.
- New gates `INTENT_GATE` and `FORMS_GATE`; `intent_runnable(epoch)` and `forms::runnable(epoch)` replace the ungated `intent_pending()` and `forms::pending()` in `settle_turn_work`. A stuck staged form (witness identity mismatch) now records an unmoved step and parks.
- New `shape()` on `RetainedIntents` and `StagedEvent` so a state-only advance (cursor, phase, loan return) counts as movement and cannot park a ring prematurely.
- Law: `🧪️turn-moved/🔣️.json` gained the ring cases (quiet-only ring charges do not move the turn; one real unit beside them does).

Not done: continuous hop progress inside one drive (the eval chain still resumes once per host round trip per budgeted `done:false` envelope); that needs a measurement after the wasm rebuild.

## Changed files
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs`
- `.../⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🧪️turn-moved/🔣️.json`
- `.../⚛️reactor/🔄️turn/🌀️poll-kernel-turn/🦀️.rs`
- `.../⚛️reactor/🔄️turn/🔌️extension-invocation-and-command-ingress/🦀️.rs`
- `.../⚛️reactor/🔄️turn/📥️receiving/🦀️.rs`
- `.../⚛️reactor/🔄️turn/📥️receiving/forms.rs`
- `.../⚛️reactor/🔄️turn/🔦️more-work-sources-and-tracing/🦀️.rs`

`ParkGate` moved to `semio-plugin-runtime-ops` (`ops_typed_operations::ParkGate`, re-exported from the turn crate) because the staged-forms crate sits below the turn crate; `🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs` and `📥️receiving/📝️forms` carry it. Verification: `cargo check -p semio-plugin-reactor-turn` ok; `runtime-ops turn_moved` 1 passed (fixture incl. ring cases); `reactor-turn parked` 1 passed. Browser effect unverified until the wasm rebuild.

## Regression of the first fix (build of 21:14) and its rollback

Browser result: MeshBox stayed Computing and no brep request was issued; `extension_invocation` still armed ~355 turns/s (was ~8000/s), typed ops `flowEvalTick/Resolve` cycling in `Worker`, gates `lease-held`, `direct-tag#admit-pending`, `pump-moved-nothing`, and `receiving adaptive-not-admitted gate=receiving:quantum-clipped-by-turn-limit` (a quote of 64 items against a turn grant of 63).

Reading: the ring parking did cut the spin ~20x, but the park licence was wrong. A ring step that changed no fuel (beyond 1), stock or shape was treated as "waiting for an input". Ring owners also wait on things that are not inputs: a grant the next turn would give (clipped quote), a lease or loan another owner must release, nested state outside `shape()`. Previously the 1-unit charge made every such step count as movement, so rings and parked typed operations (`wake_parked = moved && typed_parked_pending`) were retried each turn: a busy poll that was expensive but live. With the quiet ledger the typed operation that needed the ring's step to free a lease was never woken, and the ring was parked at that epoch: `lease-held` / `admit-pending` deadlock. This is inferred from the gates; the owner at fault is still not identified.

Rollback (all in `⚛️reactor`): `settle_ring_step`, the intent/forms gates and `shape()`s, the quiet-ledger move to turn entry and the tolerant verdicts are removed; `ParkGate` is back in the turn crate; the two ring fixture cases are removed. The extension, response, intent and form rings behave exactly as before the first fix.

Kept: `TurnMoreWorkSources` now names the owner that armed `extension_invocation` (`extension_invocation:response`, `:intent`, `:staged_form`; none of them means the extension ring itself), with a law in `🧯️retirement-drivers-and-turn-limits/🔦️more-work-sources/🦀️.rs`. The next run's `more-work streak ... sources=[...]` line identifies the spinning owner without guessing.

A correct fix needs a positive wait licence: a ring may park only when its step ended at a named external-wait gate (for responses `handle-response-action#host-event-route-pending`), never because it merely moved nothing; and a parked ring must wake on the release of the lease it waits for. Not implementable safely before the owner is named.

Changed files in this round: `🔄️turn/🔌️extension-invocation-and-command-ingress/🦀️.rs`, `🔄️turn/📥️receiving/🦀️.rs`, `🔄️turn/📥️receiving/forms.rs`, `🔄️turn/🌀️poll-kernel-turn/🦀️.rs`, `🔄️turn/🔦️more-work-sources-and-tracing/🦀️.rs`, `🔄️turn/🧯️retirement-drivers-and-turn-limits/🔦️more-work-sources/🦀️.rs`, `🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs`, `🏃️runtime/🧰️ops/🧾️typed-operations/🧪️turn-moved/🔣️.json`. Verified natively: `reactor-turn parked` 1 passed, `reactor-turn-limits retained` 2 passed.

## Principled fix design (prepared while sources are frozen; nothing applied)

Paths: `R` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor`, `I` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance`.

### Principle

The first fix failed because "this step changed nothing" was read as "this owner waits for an input". The rest of the repo already has the right protocol for typed operations: a step that really waits calls `StepContext::note_awaiting_input()` at the gate where it waits, and the driver parks it only on that declaration (`typed-operations/🦀️.rs` lines ~419-427: `awaiting` gives the short park streak, plain unmoved the long one). Rings get the same protocol, with one stricter default: **an unmoved step that did not declare a wait is polled again (baseline behaviour, never parked, never counted quiet).** So every wait that is not on the list below keeps today's live-but-costly polling, and the spin can only go away for waits that were named. That removes the whole failure class of the first fix (starved quote `64 > 63`, lease or loan held by another owner, nested state outside `shape()`).

### Wait gates (the complete positive list)

| Ring | Gate (where it is noted today) | Waits for | Wake |
|---|---|---|---|
| response | `I/🔌️plugin-app-impl/🦀️.rs:605` `handle-response-action#host-event-route-pending` or `shared-source-pending:*` | the shared host-event route (`host_events.delivering`, `action_delivery`, `routes.cache_busy`, tool tag capture/follow, scrub, press, typing settlement) to be released by its holder | the holder's release is real work of a step that is not quiet, so `typed_turn_moved` bumps `typed_input_epoch` (see Wake) |
| response/intent/command | `:597`, `:633`, `:647` same pattern (`handle-action-invocation`, `handle-command`, `handle-command-frame`) | same route | same |
| intent | `:659` (`capture_command_host_event_route` false) | same route | same |
| intent | `:661` `host_events.resumes.in_flight()` (gate not noted today; give it `handle-intent-frame#resumes-in-flight`) | the in-flight task resume to complete | `drain_task_resumes` runs in the same turn after the rings and its work is real, so the epoch bumps |
| extension | `R/🔄️turn/🔌️extension-invocation-and-command-ingress/🦀️.rs` `RetainedExtensionInvocation::step`, the `let Some(payload)=answer.payload else{return Ok(None)}` exit when `answer.retained_progress` is default | the extension answer (a `Completed`/`Request` event: an input) | event, epoch bump at turn entry |
| forms | `forms::advance` phase 4 `PATCHES.can_begin(surface)` false | patch acknowledgement (`patch-ack` event: an input) | event |

Not licences, deliberately: `receiving:*` gates (`quantum-clipped-by-turn-limit`, `turn-limit-empty`, `turn-work-zero`, `quantum-over-fuel`, `return-table-admission`, `deadline`), `step:should-yield`, `worker:admission-refused`. They mean "starved this turn", and the next turn's grant resolves them without any input.

### Wake on lease release

Invariant instead of a new scanner: a lease (shared route, loan, escrow slot) is released by a step of its holder, and only steps that declared a wait are subtracted from the turn's work (quiet ledger). The holder's releasing step is not a declared wait, so its fuel/stock counts, `moved` is true, `note_input()` bumps `typed_input_epoch`, and every parked ring and every parked typed operation wakes (`wake_parked` too). The first fix broke exactly this: it also subtracted undeclared steps, including the one that would have released the lease. Law below pins it.

### Core patch C (needed by every variant)

1. `R/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs`, next to `take_quiet_typed_operation_work` (`ParkGate` stays in the turn crate):
```rust
/// 🅿️ Whether one retained-owner ring step moved: it did unless it ended at a declared wait without spending beyond the lifecycle minimum charge. An undeclared unmoved step is starved, not waiting, and is polled again.
pub fn ring_step_moved(fuel_before:u64,fuel_after:u64,awaiting:bool,owner_moved:bool)->bool{
    owner_moved||!awaiting||fuel_after>fuel_before||fuel_before-fuel_after>TYPED_OPERATION_MINIMUM_CHARGE
}
/// 🅿️ Settles one ring step: reads and clears the declared wait, and hands a step that did not move to the quiet ledger so the turn does not count it as the input that wakes the ring again.
pub fn settle_ring_step(cx:&semio_framework_job::StepContext<'_>,spent:u128,fuel:u64,owner_moved:bool)->bool{
    let awaiting=semio_framework_job::StepContext::take_awaiting_input();
    let moved=ring_step_moved(fuel,cx.fuel_remaining(),awaiting,owner_moved);
    if !moved{QUIET_TYPED_OPERATION_WORK.with(|work|work.set(work.get().saturating_add(cx.original_work_units_spent().saturating_sub(spent))))}
    moved
}
```
2. `R/🔄️turn/🌀️poll-kernel-turn/🦀️.rs`: right after `admit_turn_entry(budget, cx)?;` add `semio_plugin_runtime_ops::ops_typed_operations::take_quiet_typed_operation_work();` (ring steps run before the typed drive and charge the ledger; the existing take before the typed drive stays but must not clear it: move the existing `take_quiet_typed_operation_work();` line before `plugin_continue_typed_operations` to be removed, and keep the one after the drive that reads the total).
3. Every ring step is bracketed the same way (shown per variant): `StepContext::take_awaiting_input();` before the owner step (drops a stale flag), `settle_ring_step(cx,spent,fuel,owner_moved)` after it, then `GATE.record(moved,occupied,epoch)`.
4. The gate sites in the table call `semio_framework_job::StepContext::note_awaiting_input();` immediately after their `cx.note_silent_gate(..)`. For `:605/:597/:633/:647` the one-line edit is `cx.note_silent_gate(reason,None);semio_framework_job::StepContext::note_awaiting_input();return Ok(None)`. The typed-operation path already clears the flag before each unit (`typed-operations/🦀️.rs:419`), so the extra call is harmless there.

### Variant R (response ring is the owner)

`R/🔄️turn/📥️receiving/🦀️.rs`, `advance_responses`:
```rust
// before: let before=(cx.fuel_remaining(),cx.retained_progress(),owner.shape());let mut moved=false;
let before=(cx.retained_progress(),owner.shape());let(fuel,spent)=(cx.fuel_remaining(),cx.original_work_units_spent());let mut moved=false;
semio_framework_job::StepContext::take_awaiting_input();
// ...owner.step as today...
// before: moved|=result.is_err()||(cx.fuel_remaining(),cx.retained_progress(),owner.shape())!=before;
let moved=semio_plugin_runtime_ops::ops_typed_operations::settle_ring_step(cx,spent,fuel,moved||result.is_err()||(cx.retained_progress(),owner.shape())!=before);
```
(`take_awaiting_input` goes right before `owner.step(...)`.) Gate sites: `:605` (and `:597/:633/:647`). Intent and forms rings untouched, extension ring untouched.

### Variant I (intent ring is the owner)

`R/🔄️turn/📥️receiving/🦀️.rs`: add `static INTENT_GATE:crate::ParkGate=const{crate::ParkGate::new()};` to the `INTENTS` thread_local, `intent_runnable(epoch)=intent_pending()&&!INTENT_GATE.with(|gate|gate.parked(epoch))`, and in `advance_intents`:
```rust
let epoch=runtime.typed_input_epoch.get();if INTENT_GATE.with(|gate|gate.parked(epoch)){return Ok(())}
let Some(mut owner)=...take()...else{return Ok(())};
let before=(cx.retained_progress(),owner.shape());let(fuel,spent)=(cx.fuel_remaining(),cx.original_work_units_spent());
semio_framework_job::StepContext::take_awaiting_input();
let result=loop{...as today...};
// after the outputs for-loop, before `owner.output_count=0;`
let moved=semio_plugin_runtime_ops::ops_typed_operations::settle_ring_step(cx,spent,fuel,!matches!(result,Ok(false))||owner.output_count!=0||(cx.retained_progress(),owner.shape())!=before);
INTENT_GATE.with(|gate|gate.record(moved,1,epoch));
```
with `RetainedIntents::shape()=(self.batches.len(),self.current.is_some(),self.dirty_cursor,self.intent_done,self.closing,self.intent_source.is_some(),self.value.is_some(),self.output_count,self.witness.source_is_returned(),self.failure.is_some())` (the loop inside `advance_intents` repeats steps until a yield, so a declared wait from the last iteration is the one read). `R/🔄️turn/🔦️more-work-sources-and-tracing/🦀️.rs`: `intent_pending()` becomes `intent_runnable(epoch)` in `settle_turn_work`. Gate sites: `:659`, `:661` (add the missing `cx.note_silent_gate("handle-intent-frame#resumes-in-flight",None);`). Note `capture_command_host_event_route` can return false for `cx.should_yield()`/cancel too: the site must declare the wait only on the pending branch: `if !self.capture_command_host_event_route(..)?{if self.lifecycle_ref().shared_command_source_pending(){semio_framework_job::StepContext::note_awaiting_input();}return Ok(None)}`; apply the same guard at `:597/:605/:633/:647` so a yield or cancel is never mistaken for a wait.

### Variant E (the extension ring itself is the owner)

`R/🔄️turn/🔌️extension-invocation-and-command-ingress/🦀️.rs`:
```rust
// RetainedExtensionInvocation::step, replace
//   let Some(payload)=answer.payload else{return Ok(None)};
let Some(payload)=answer.payload else{if answer.retained_progress==semio_framework_value::RetainedCloneProgress::default(){semio_framework_job::StepContext::note_awaiting_input();}return Ok(None)};
// advance_retained_extension_invocation
let before=(cx.retained_progress(),owner.shape());let(fuel,spent)=(cx.fuel_remaining(),cx.original_work_units_spent());
semio_framework_job::StepContext::take_awaiting_input();
let result=owner.step(cx).await;...
let moved=semio_plugin_runtime_ops::ops_typed_operations::settle_ring_step(cx,spent,fuel,!matches!(result,Ok(None))||(cx.retained_progress(),owner.shape())!=before);
```
A budgeted compute that is still running reports progress or fuel, so it stays `moved`; only an answer that carries neither payload, refusal nor progress is a wait. If the probe shows the ring itself spinning on a compute that reports nothing, this variant would park a real computation: in that case do not park, and make the extension answer carry its slice progress instead (then the spin is genuine work).

### JSON law (language-agnostic, schema-first)

`R/🏃️runtime/🧰️ops/🧾️typed-operations/🧪️ring-park/🔣️.json`:
```json
{"steps":[
{"name":"declared wait that spent only the minimum charge parks","fuelBefore":100,"fuelAfter":99,"awaiting":true,"ownerMoved":false,"moved":false},
{"name":"declared wait that spent nothing parks","fuelBefore":100,"fuelAfter":100,"awaiting":true,"ownerMoved":false,"moved":false},
{"name":"starved step (quantum clipped, lease held) is not a wait","fuelBefore":100,"fuelAfter":99,"awaiting":false,"ownerMoved":false,"moved":true},
{"name":"declared wait that also spent real fuel moved","fuelBefore":100,"fuelAfter":90,"awaiting":true,"ownerMoved":false,"moved":true},
{"name":"owner reported progress","fuelBefore":100,"fuelAfter":100,"awaiting":true,"ownerMoved":true,"moved":true},
{"name":"fuel refund counts as movement","fuelBefore":100,"fuelAfter":101,"awaiting":true,"ownerMoved":false,"moved":true}],
"laps":[
{"name":"starved ring never parks","occupied":1,"verdicts":[true,true,true,true,true,true],"parkedAfter":false},
{"name":"declared waits park after two per owner","occupied":1,"verdicts":[false,false],"parkedAfter":true},
{"name":"one moved step restarts the lap","occupied":1,"verdicts":[false,true,false],"parkedAfter":false}],
"lease":[
{"name":"waiting steps are quiet, the holder's release is real work and wakes","spent":19,"quiet":4,"start":10,"stockMoved":false,"moved":true},
{"name":"waiting steps alone do not wake","spent":14,"quiet":4,"start":10,"stockMoved":false,"moved":false}]}
```
Rust harness beside the existing `turn-moved` law in the same file (`include_str!("🧪️ring-park/🔣️.json")`): `steps` call `ring_step_moved`; `laps` feed a `ParkGate` with `record(verdict,occupied,7)` and compare `parked(7)`; `lease` call `typed_turn_moved(spent,quiet,start,stockMoved)`. A second native law in `R/🔄️turn/🧪️tests/🅿️parked-owners/🦀️.rs`: a ring step that notes `note_awaiting_input()` twice yields zero runnable turns at the same epoch, and the same ring without the declaration stays runnable for 1 000 polls. Third-party cross-check: the lap law is the same as the existing `ParkGate` law; the verdict table is checked by the TypeScript twin (a 10-line `node:test` that reads the same JSON and re-implements the one-line predicate), per CLAUDE.md.

### Apply and verify

Apply Core C plus exactly one of R, I, E (more than one only if the probe names more than one owner; the names are `extension_invocation:response`, `:intent`, `:staged_form`, none = ring E). Verify natively with `cargo check -p semio-plugin-reactor-turn`, `-p semio-plugin-runtime-ops`, `-p semio-plugin-instance` (site edits) and `test ... ring_park`, `parked`, `turn_moved`. In the browser expect: `extension_invocation` sources gone between brep requests, no `lease-held`/`admit-pending` runs, `invoke-extension` for MeshBox at ~t+3 s as before. If the spin remains with the owner named, the wait gate of that owner is missing from the table: read its `silent gate` line (`worker:`/`handle-*`) from the same run and add it to the list rather than loosening the verdict.

## Fix applied: core patch plus variant R (probe named the response ring)

Probe (23:52 build, 15 s): `extension_invocation`+`extension_invocation:response` 8 474, with `command_ingress` 5 165, with `typed_operation` 4 964; intent and staged_form never. The log contains no `handle-response-action#host-event-route-pending` and no `shared-source-pending:*` gate at all (gates seen: `worker:pump-moved-nothing` 10 090, `manifest#step-slice-spent-nothing` 5 365, `worker:admission-refused`, `typed-source#*-in-flight`, `receiving:quantum-clipped-by-turn-limit`), and spin turns print no `receiving exit` line. So the spinning response owner is not at the route gate. `RetainedResponse::step` has exactly one pure wait that executes before any receiving call: `else if self.request.is_some()&&!self.finished{return Ok(None)}`, an owner created by the first `retain_completed` call whose `Completed` body (`input`) has not been filled yet. That wait ends with an input event (the second `retain_completed` call arrives with an event, bumping the epoch), so it is the licensed wait; it is declared there. The route gates are declared too (guarded by `shared_command_source_pending()` so a yield/cancel is never read as a wait). The rolled-back build is not stalled (coordinator correction: MeshBox done at t+9.2 s).

Edits (all under `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`):
- `⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs`: `ring_step_moved`, `settle_ring_step`, `ring_park_laws`.
- `⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🧪️ring-park/🔣️.json`: new fixture (steps, laps, lease).
- `⚛️reactor/🔄️turn/🌀️poll-kernel-turn/🦀️.rs`: quiet ledger cleared at turn entry (was just before the typed drive, which discarded ring charges).
- `⚛️reactor/🔄️turn/📥️receiving/🦀️.rs`: `advance_responses` brackets the owner step (`take_awaiting_input` before, `settle_ring_step` after, stock+shape verdict); `note_awaiting_input()` at the input-pending wait.
- `🧵️instance/🔌️plugin-app-impl/🦀️.rs` lines 597, 605, 633, 647: declare the wait when `shared_command_source_pending()` (line numbers were exact).
- `⚛️reactor/🔄️turn/🧪️tests/🅿️parked-owners/🦀️.rs`: lap law reading the same fixture.

Natively green: `semio-plugin-reactor-turn parked` 2 passed (lap law and the existing extension law); `semio-plugin-runtime-ops ops_typed_operations` 8 passed including `ring_park_steps_and_lease_release_follow_the_shared_fixture` and `turn_moved`; `cargo check -p semio-plugin-instance-app` ok. Intent/forms/extension rings are untouched (baseline), so a spin that remains with a different source name needs its own declared wait, not a looser verdict. What this cannot prove natively: that the spinning owner is the one waiting at the input-pending branch; if `extension_invocation:response` stays armed after the rebuild, the next probe line plus the silent gate of the response step (`StepContext::silent_gate_text`) names the missing wait.

## 03:18 build: MeshBox 1.2 s, then a fatal `InvariantViolated` (analysis and partial fix)

Result of the core+R build: MeshBox 4-7 s -> 1.2 s; InsetMeshFaces then stays Computing and with diagnostics the procedural actor dies ~t0+14 s with `typed command requires its complete original source and receiving recipient`.

**Where the fault is raised.** Only `refused()` in `🔌️plugin/🎮️command/🎟️typed/🦀️.rs:30`, reached from `OriginalTypedCommandSource::validate` (called first by `select_argument`, `capture_metadata`, `capture_command`, `produce_action`, `admit_wire`, `handoff`, `close_step`). It fires when either the source's `OriginalSourceBinding` (operation, generation, payload authority, clock binding, clock fn, absolute deadline) differs from the current `StepContext`, or the receiving-decoder identity differs. A typed command source is therefore valid only inside the call (crossing of up to 511 polls) that admitted it: if a command's custody outlives that call, the next crossing's context no longer matches and the actor is killed. Nothing in the 03:18 log names which of the two mismatched; `validate` now returns two distinct messages (`...source binding ... differs from this call` / `...receiving decoder identity differs from this call`), so the next fault names it.

**What the log shows before the fault.** Procedural spins 1 299 consecutive empty turns (`command_ingress`+`extension_invocation`+`extension_invocation:response`, effects=0, no typed operation armed, seen 5311 -> 6609, ~2.1 s), i.e. several crossings of 511 polls, then dies in the burst of 58 `plugin_exchange entry command=true` and ~60 `receiving:ran` lines (the command received step by step) that follows it. So the command custody is held across crossings while waiting on something, which the old 4-7 s timing never reached. No `host-event-route-pending`/`shared-source-pending` gate appears anywhere in the window (the log prints silent gates only through typed-operation lines, and none run).

**Defect in my previous patch (fixed now).** I declared the wait with `note_awaiting_input()` also at the shared handlers `handle-action-invocation`, `handle-command`, `handle-command-frame` (`🧵️instance/🔌️plugin-app-impl/🦀️.rs`). Those run for typed commands too, and the typed-operation driver reads the same flag (`typed-operations/🦀️.rs:422`) to choose the short park streak (64 units) over the long one (4096). A typed command waiting for the host-event route was parked early and woken only by the next real movement, so it could idle across crossings: this matches the stalled InsetMeshFaces and the custody outliving its call. The declaration now exists only in `handle_response_action` (response ring only, the sole caller is `advance_responses`) and at the response input-pending branch. `cargo check -p semio-plugin-command -p semio-plugin-instance-app` ok.

**Why the response owner stays armed (answer to point 2).** Not a second spin: `response_runnable(epoch)` is true because the epoch bumps every turn while `command_ingress` does real work, which unparks the response gate each turn (a declared wait parks only until the next epoch bump). With the command no longer stalled the epoch stops churning and the response owner parks. The orphan response (first `retain_completed` call created the slot, no input yet) is only a wait, never work.

**Not done, honestly:** I could not prove from the log that early parking of the typed command is the only reason the command spans crossings; the 1 299-turn window has no gate output. If the next fault names the binding or the decoder and the command still outlives its crossing, the next step is to make `command_ingress` complete or retire its typed command source at a crossing boundary (the source is bound to one call by design) instead of holding it, with a fixture law over the crossing count. A hard actor kill from `validate` on a retained source is a pre-existing hazard that the earlier timing hid.

Files changed in this round: `🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs` (three declarations removed), `🔌️plugin/🎮️command/🎟️typed/🦀️.rs` (two distinct refusal messages).

## Crossing-boundary fix (typed command source outliving its crossing)

Contract: `OriginalTypedCommandSource` retains every original input until its exact pending command receives custody (docstring). Its binding (operation, generation, authority, clock, deadline) is that custody; the receiving decoder identity is only present in the call that carries a command page. A call without it is not a violation: the source waits.

Fix in `🎮️command/🎟️typed/🦀️.rs`: pure `call_admission(binding_matches, admitted, current) -> Admit|Wait|Refuse`. Foreign binding -> Refuse (still fatal, genuine misuse). Decoder absent or different -> Wait (`typed-source#decoder-absent-in-call` silent gate, step returns no progress, source keeps custody). `validate` is replaced by `admissible` in `select_argument`, `capture_metadata`, `capture_command`, `produce_action`, `admit_wire`, `handoff`, `close_step`.

Law: `🎮️command/🎟️typed/🧪️tests/🧫️fixtures/🛂️call-admission.json` (cases plus crossing sequences, never a Refuse for a source keeping its binding), harness `call_admission_laws` in the same crate.

Native results: `semio-plugin-command call_admission` 1 passed; `semio-plugin-reactor-turn parked` 2 passed; `semio-plugin-runtime-ops ops_typed_operations` 8 passed (ring_park, turn_moved included); `cargo check` of `semio-plugin-instance-app`, `semio-plugin-command`, `semio-plugin-reactor-turn` rc=0.

## Orphaned typed command source (07:12 build, ~5 s per node)

Evidence (`example-switch-diag.log`): command seq=51 sat in `command_ingress` for 16,384 turns (`command silent ... gate=shared-source-pending:typed-command`, then `plugin.command-stalled`). The gate comes from `capture_command_host_event_route` failing, and `Lease::wait_reason` skips `lease-source-pending`, so the lease holder was None while `original_typed_command.pending()` was true: the lane that began the source released the lease (`settle_command_lease` on `Ok(Some)`) before the source settled. A queued lane is granted only when `!pending`, resumes start only when the source is not pending, and only the maintenance ladder retired it, one micro-step per job session. Each stuck turn re-ran command exchange (`plugin_exchange entry command=true`), which kept `command_ingress` and the response ring (waiting behind the same shared source) armed.

Fix: `Lease::orphans_source(pending)` (no holder while the source is pending) in `🧵️instance/📨️dispatch/📥️staging/📣️host-event-routing/🦀️.rs`. `🔌️plugin-app-impl` step retires such a source itself (only when the named pending reason is `typed-command`, no resume in flight, no action ingress) through `close_original_typed_source`, so the queue is granted on the next turn. `OriginalTypedCommandSource::closable(cx)` keeps a custody-bearing source with a foreign binding or decoder from being closed (and from killing the actor). Law: script `aSourceLeftPendingByAReleasedLaneIsOrphanedUntilItIsRetired` in the lease `🧪️tests/🔣️.json`. Natively: `semio-plugin-instance-dispatch host_event_routing` 4 passed; `cargo check` of `semio-plugin-instance-app` and `semio-plugin-command` ok.

Caveat: the exact residue that the released lane leaves (construction admission vs a custody field) is inferred from the snapshots (`typed_receipt/meta/input=false`, source pending); the fix is independent of which one. `advance_receipt` and `admit` still use the strict `validate`.

## One response step per host turn (09:53 build, 5 to 8 s per node)

Per-turn evidence is in the `reactor more-work` lines (each prints that turn's silent gate): `command_ingress`+`:response` with `manifest#step-slice-spent-nothing` 8,853 turns; `extension_invocation`+`:response` with no gate 7,267 turns; typed-op turns `worker:pump-moved-nothing` 2,231+.

1. Manifest step slice: `step_slice` in `🏃️runtime/🎞️command/📥️custody/🛂️manifest` repeats a receiving step inside the turn and notes `step-slice-spent-nothing` when a step pays nothing. The only no-pay wait in the chain it drives (surface refresh, metadata, projection) is `registry.cached_capture.is_some()` in `🪟️surfaces/native.rs` and `read.rs`: the command waits for the surface registry capture lease. Which lease holder is still not proven; both wait sites now note distinct gates (`surface#refresh-awaits-capture-release`, `surface#capture-held-by-other`) so the next log names it.
2. `worker:pump-moved-nothing` is a declared wait: the worker job is blocked on its extension answer (invoke-extension). It is not a lost wake; it is the visible edge of the response lane being slow. Many `flowEvalTick`/`flowEvalResolve` operations sit in the Worker stage at once, which also saturates worker sessions.
3. `worker:admission-refused` (478) is the process-wide worker session capacity (`interactive-job.admission-capacity`) while earlier operations still hold sessions; it is a consequence of 2, not a payload-ledger refusal.

Root cause: `advance_responses` took exactly one retained-response step per host turn (capture the view, build the actor metadata 64 bytes at a time, dispatch, close each owner), the same defect the intent route had (`📓️` 10 048 one-step turns). Fix: `advance_responses` now repeats the step while it progressed, added no host-bound effect and the quiet slice (8 ms) is open (`response_step_repeats` in `⏱️quiet-slice-turn`), law `🔣️.json` `responseRepeat` with test `a_retained_response_step_repeats_only_while_it_progresses_quietly_inside_the_slice`. Natively: `cargo check` of reactor-turn, plugin-program and instance-app ok; the fixture was checked against the predicate; the companion test crate `semio-plugin-reactor-turn-tests` does not compile for an unrelated reason (a `poll` call in `🧪️tests/🪜️clock...`), so the new test has not run.

Test crate repair: `semio-plugin-reactor-turn-tests` did not compile because `🧪️tests/🪜️clock-reads/🦀️.rs` called `Pin::poll` without the `Future` trait in scope and mutated `previous` inside the `poll_fn` closure while reading it afterwards. Fixed in the test (import `Future`, keep `previous` in a `Cell`). The whole crate now passes: 9 passed, 0 failed, including `a_retained_response_step_repeats_only_while_it_progresses_quietly_inside_the_slice`.

## Candidates for the heavy nodes (static, no edits; waiting for the 13:44 diag log)

Timeline: MeshBox 1.0 s, Inset 2.6 s, Extrude 5.7 s, Analyze and FacetedBRepFromMesh 7.3 s. The cost grows with mesh size, so look for a per-byte or per-item step, not a fixed wait.

1. Per-element receive steps (most likely). `📦️completed/🦀️.rs` decodes a response one funded unit at a time: `pack_step` calls `advance_original_step` with `maximum_items:1` per unit, `fields_step` copies strings one `char` per step (`string_offset`, `chars().next()`), and `OriginalResponseActionSource.advance_actor` builds the actor in 64-byte pieces. After the response-repeat fix the cost is units per payload divided by units per 8 ms slice. A mesh result is large, so the step count scales with payload size and each 8 ms slice then ends in a host turn. Discriminator: `receiving:ran` and `more-work` lines with `extension_invocation:response` and no gate dominate the heavy nodes only. Candidate fix: step several units per `through` call (batch within `advance_original_step`), or raise the per-unit item grant above 1.
2. Quiet slice too short for payload work. `QUIET_TURN_SLICE_US=8000` ends the repeat; each turn then pays render, publish and host round trip (about 1 ms measured per turn). If response turns are about 8 ms of work plus about 1 ms overhead, the ceiling is about 89 percent, so this is not the 6 s. Only matters if turns are far shorter than 8 ms (check `elapsed_us` on the `guest linear memory` lines).
3. Copy and capacity grants per turn. `receiving:quantum-clipped-by-turn-limit` and `receiving:quantum-work-clipped-by-fuel` exits mean the receive quantum is clipped by the turn limit, so a big payload is received in many clipped quanta. Discriminator: count of those exits per node. Candidate fix: size the receive quantum from the response length instead of the fixed share.
4. Surface capture lease. `surface#capture-held-by-other` or `surface#refresh-awaits-capture-release` gates on `command_ingress` turns while a response is in capture phases. Capture is bounded (about ten funded units) so this should be small now; a count in the thousands would mean a leaked holder (a response owner abandoned mid-capture).
5. Worker session capacity. `worker:admission-refused` still above a few dozen means operations queue behind sessions of operations that wait for responses; it then falls with 1 to 3.
6. Tessellation budget per turn. The brep worker job is stepped by `session.pump_one_for_interactive_turn` with `step_fuel=min(fuel,contract.max_work_units_per_step)` and `max_step_micros`; a heavy node whose step budget is small pays one host round trip per pump. Discriminator: `typed_operation` turns with `worker:pump-moved-nothing` NOT followed by a response arrival (that is a real compute step, not a wait). Candidate fix: raise the contract's per-step micros or repeat the pump in the quiet slice like the response ring.

Plan once the log arrives: count per node the turns per source set and gates between `invoke-extension` and publish; pick 1 or 3 if `receiving:*` exits dominate, 6 if worker pump turns dominate.

## Per-node analysis of `example-switch-diag.log` (40 s Mesh Workbench switch, diag mode)

Only actors `w2` (procedural guest, 216 657 lines) and `w3` (13 turns) are traced. The extension and job-worker sides are not in the log.

| Measure | Value |
|---|---|
| Guest turns of `w2` | 18 573 over 45.7 s, guest time 9.7 s (21 %) |
| Turns whose only source is `typed_operation` | 15 488, 23.7 s wall (52 %), guest time 49 us each (0.8 s in all), 1.53 ms wall each |
| Their gate | `worker:pump-moved-nothing` (15 149 plus 960 mixed), `worker:admission-refused` (about 460) |
| `receiving:*` exits | ran 8 927, quantum-clipped-by-turn-limit 57, no-plan 6, decoder-admission 2 |
| Per hop | `flowEvalTick` 0.4 to 0.65 s and `flowEvalResolve` 0.3 to 0.5 s in the Worker stage, nearly independent of the node; then 0.1 to 0.4 s of `extension_invocation` turns (mean guest 7.6 ms) |

Candidates:
1. Per-element response decode: rejected (response turns are 200 of 18 573, 0.3 s).
2. Clipped receive quanta: rejected (57 of 8 984 exits).
3. Surface capture lease: rejected (no `surface#capture-held-by-other` gate in the top gates).
4. Worker session capacity: minor (about 460 turns, 2.5 %).
5. Worker pump: confirmed as the dominant wall time, but not as guest cost. Each spin turn runs two to three 64-unit laps (`units=64` once per lap), parks, and is woken again by the same turn.
6. Quiet slice: rejected.

Cause of the self-wake that this log pins down: fuel at the continuation trace is 49 999 925 of 50 000 000, so a turn spends about 75 units: 64 are quiet lifecycle charges and about 11 are not. `poll-kernel-turn` took `start = 0` when the call has a start progress, so the 11 units spent by admission and ingress before the typed drive counted as movement, `moved` was true on 11 218 turns whose stock delta was 0, `note_input` woke the op it had just parked, and the turn reported `typed_operation` more-work.

Fix: `start` is the work spent at entry for every call (`let original_work=cx.original_work_units_spent();`), and a woken parked op now prints `[TRACE] typed-wake stock_moved= spent= quiet= start=` so the next log names any remaining cause. Not yet confirmed by a live log: the 400 to 650 ms of a hop is waiting on a side this log does not trace. The extension and job-worker actors need diagnostics armed to attribute it.

## Per-hop work of the flow eval session in the procedural guest (static read, no edits, for the symbolized profile)

Paths under `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/` (`H`). The cost the profile saw is flat (1 to 2 % per function), which fits many whole-graph passes per hop rather than one hot loop.

What one tick hop does (`MountedPreviewTick` in generation3d calls into `H/⏱️eval-session`):
1. `evaluate_cold_step_with_seeds` (`H/🌳️host-evaluation-history/🧮️evaluation-steps-and-tree-building`): `build_tree` (`project_tree`: `raw_dag_snapshot`, `dag_host_snapshot_execution_rows`, `tree_from_dag`), `build_seeds`, then `TreeSnapshot::capture`, which clones the whole tree and every seed dictionary, then `compute_dirty_set`, then `evaluate_channels_budgeted`, then `build_channel_eval_json` for the whole graph.
2. `finish_preview_tick` (`H/⏱️eval-session/🌡️baseline-tick-sync-and-eval-json`): `host.last_eval_json.clone()` (whole eval JSON), `build_flow_status_json`, `repaint`, which does `eval_json().to_owned()`, a second `to_owned()` for the converged copy, and, on an unconverged hop, `merge_unanswered_eval_entries` that parses both the live and the converged JSON, clones the object map and re-serializes it.
3. `capture_baseline_from` on convergence, and `install_baseline_into` with `previous_snapshot.clone()` (a `SharedOwner`, cheap if it is an alias, to be confirmed in the profile).

Candidates, in the order I would expect them in the profile:

| # | Where | What repeats | Expected scaling |
|---|---|---|---|
| A | `project_flow_status_json` (`H/🚦️eval-status`) calling `blocked_ports(id)` for every widget | `project_widget_blocked_ports` calls `project_tree` again for each widget that is not an input or output, so one status build costs one full tree build per node, plus a `find` and several `synapses.iter().any(...)` passes per channel | O(N) tree builds of O(N) each, per status build |
| B | Status builds per hop: `sync`, `finish_preview_tick`, `status_json_for_snapshot` (called on every render by `flow_backed_node_graph_extras`), `status_json_for_host` | Each one reruns candidate A. `status_json_for_snapshot` also calls `flow_operator_registry()` when the session has no registry, which constructs the whole operator registry per call | per hop, per render |
| C | `compute_dirty_set` (`🧠️neural/⚙️engine/🧱️model/🔏️hash-and-dirty-set`) | For each node: a linear `find` in the previous tree, `neuron_key_hash` of both neurons (hashes the whole params dictionary, any embedded payload included, and the nested cluster subtree sorted per call), and `incoming_edges_signature`, which filters all synapses, per node. Run twice per hop: in `evaluate_cold_step_with_seeds` and again in `project_pending_widget_ids` (`pending_eval_widget_ids`, which also rebuilds tree, seeds and snapshot) | O(N^2) in nodes and edges, hash cost linear in params size |
| D | `TreeSnapshot::capture` | Deep clone of the tree and all seeds per hop; `PartialEq` for the snapshot compares both whole structures | O(document) per hop |
| E | Eval JSON strings | `last_eval_json` is rebuilt for the whole graph (`build_channel_eval_json`) and then cloned three times (`state.eval_json`, `painted_eval_json`, `converged_eval_json`); the parse and merge in `merge_unanswered_eval_entries` repeats per unconverged hop | O(total outputs) per hop; large if channels carry mesh or brep payloads |
| F | `flow_backed_node_graph_extras` | `host_snapshot_json` serializes the whole document and `eval_json` is copied to a new `String` on every graph render triggered by a hop | O(document) per rendered hop |

How to read the symbolized profile against this:
- If `project_tree`, `raw_dag_snapshot`, `dag_host_snapshot_execution_rows` or `tree_from_dag` dominate, A and B are the cause. The fix is to build the tree once per status build and pass it to `project_widget_blocked_ports`, and to cache the registry in the session.
- If `neuron_key_hash`, `hash_dictionary`, `incoming_edges_signature` or `compute_dirty_set` dominate, it is C. The fix is to hash each neuron once into an id-keyed map and group synapses by target before comparing.
- If `Tree::clone`, `Dictionary::clone` or `TreeSnapshot::capture` dominate, it is D. The fix is to move the tree and seeds into the snapshot instead of cloning.
- If `serde` or `pack_json` parse and write functions and `String` clones dominate, it is E or F.

Static caveat: I have not measured any of these. The hop times are nearly independent of the node (0.3 to 0.65 s), which favours the whole-graph candidates A to D over per-node compute.

## Patch plans for candidates A to F and the per-hop pass law (design only, tree frozen until "snapshot taken")

Crate roots: `FH` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/`, `NE` = `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/`, `UI` = `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/`.

Why the cost is flat per hop: `project_tree` (`FH/🌳️host-evaluation-history/📝️dag-sync-widget-properties-and-canvas-settings::raw_dag_snapshot`) is itself quadratic. It calls `widget_node_size` per widget (each scans all synapses in `neuron_io_layout`), `would_create_cycle` per edge against the accepted list, and `resolve_synapse_port` twice per edge, each doing a linear `find` over the widgets plus a `widget_io_ports` layout scan over all synapses. A status build then calls it once per widget (A). So one status build is O(N * (N*E + E^2)) and a hop does it two to four times. The cost scales with graph size and not with the node's own work, which matches the profile.

### Step 0: pass census (the measurement, also the law's probe)

- New module `NE/🧮️pass-census/🦀️.rs`: thread-local `Cell<u64>` counters for `tree_builds`, `snapshot_captures`, `dirty_passes`, `status_builds`, `status_tree_builds`, `registry_builds`, `eval_json_copies`, `document_serializations`; `note(Pass)`; `take() -> PassCensus` (read and clear). One increment per pass, no allocation, always compiled in (a thread-local add is below the noise of the passes it counts), so no feature flag and no second code path.
- Call sites: `FlowHost::project_tree` (tree_builds), `TreeSnapshot::capture` and the new `capture_owned` (snapshot_captures), `compute_dirty_set` (dirty_passes), `build_flow_status_json` and `project_flow_status_json` (status_builds), `flow_operator_registry()` callers in `status_json_for_snapshot` (registry_builds), `FlowEvalSession::finish_preview_tick` and `repaint` clone sites (eval_json_copies), `flow_backed_node_graph_extras` (document_serializations).

### The hop law (JSON, language-agnostic)

- Fixture: `FH/🧪️tests/🧫️fixtures/⏱️hop-passes/🔣️.json`, harness `FH/🧪️tests/🔬️unit/⏱️hop-pass-laws/🦀️.rs` (native only, `#[cfg(not(target_arch = "wasm32"))]`).
- Fixture shape:
  - `graphs`: `{ "name": "chain-7", "nodes": 7 }` and `{ "name": "chain-28", "nodes": 28 }`, the first Mesh Workbench-sized (7 nodes: sliders, a chain of operators, a preview), the second four times larger. The harness generates the chain from the fixture-family operators (`FixtureOperatorFamily::Math`, `add` nodes plus one slider and one preview), loads it through the host's snapshot loader and runs it through a `FlowEvalSession`.
  - `hops`: `coldTick`, `parkedWaveTick`, `resumeTick`, `convergedTick`, `render`, `renderUnchanged`. Each row has `ceilings` over the census fields, for example `coldTick: { treeBuilds: 1, snapshotCaptures: 1, dirtyPasses: 1, statusBuilds: 1, statusTreeBuilds: 1, registryBuilds: 0, evalJsonCopies: 1 }`, `renderUnchanged: all 0 except documentSerializations 0`.
  - `scaling`: `"identical"`: the ceilings are constants, and the harness runs both graph sizes against the same ceiling table, so any pass that still scales with the node count (A, B, C) fails at 28 nodes even when it would pass at 7. A second assertion, `maxTreeNodeVisits` is not needed, because per-pass linearity is covered by the unit laws below.
- Per-pass linearity laws (same style, own fixtures): `NE/🧪️tests/🧫️fixtures/🧭️dirty-set/🔣️.json` with a 200-node chain and a diamond, asserting `compute_dirty_set` output equals the old quadratic result (kept in the test as the oracle) and that the comparison count counter stays under `4 * (nodes + edges)`. `FH/🧪️tests/🧫️fixtures/🚧️blocked-ports/🔣️.json`: the index equals per-widget `project_widget_blocked_ports` on the same graphs.
- Third-party cross-check (project rule): the dirty-set oracle is `petgraph` reachability (dev-dependency only) over the same trees.

### Fix 1 (A, B): the status projection built once per hop, blocked ports from one tree

- `FH/🚦️eval-status`: `project_flow_status_json` gets a `BlockedPortsIndex` instead of the `blocked_ports` closure: `BlockedPortsIndex::build(host_snapshot, kind_infos, channels, tree: &Tree) -> HashMap<String, Vec<String>>`.
  - One pass over `tree.synapses` builds `wired: HashMap<(to, to_port), Vec<from>>`.
  - One set `ready_sources` = `channels.outputs` keys plus the ids of input widgets (slider, note, image).
  - One pass over the widgets, each `widget_operator_info` resolved once, emits the missing ports.
  - Total O(N + E).
- `project_widget_blocked_ports` stays only as the single-id read of that same index (so `FlowHost::widget_blocked_ports` and the status projection cannot drift), and loses its own `project_tree` call: callers pass the tree.
- `FH/⏱️eval-session/🌡️baseline-tick-sync-and-eval-json`: `status_json_for_snapshot` and `status_json_for_host` take the hop's tree. `sync`, `finish_preview_tick` and the render read share one `StatusProjection { tree, remaining, json }` computed once per hop and stored on the session as `status: Option<(u64 document_revision, u64 eval_epoch, SharedOwner<String>)>`. The render path returns the cached text when both revisions match.
- Registry: `flow_operator_registry()` is built per `status_json_for_snapshot` call when the session has none. Cache it in a thread-local `Rc<Registry>` keyed by `flow_extension_registry_generation()` (one build per generation, `registry_builds` ceiling 0 after the first).
- `raw_dag_snapshot` itself becomes linear, which also speeds `project_tree` for every other caller (evaluation, compile literal, focus camera):
  - `widget_by_id: HashMap<&str, &Widget>` for `resolve_synapse_port` (replaces the linear `find`).
  - `ports_by_id: HashMap<&str, (Vec<IoPortSpec>, Vec<IoPortSpec>)>`, one `widget_io_ports` per widget (replaces the layout scan per edge endpoint).
  - `synapses_by_widget: HashMap<&str, Vec<&SynapseSpec>>` passed to `neuron_io_layout` and `widget_node_size` (replaces the full synapse scan per widget).
  - `would_create_cycle` replaced by an incremental reachability set: keep `reach: HashMap<&str, HashSet<&str>>` of the accepted edges and test `reach[target]` contains `source` before accepting, updating ancestors on accept (or union-find with cycle check since the graph is acyclic: topological levels). Output must equal the current accepted-edge order (law: same edges kept as today on the fixture graphs including a rejected cycle).

### Fix 2 (C): a linear dirty set computed once per hop

- `NE/🧱️model/🔏️hash-and-dirty-set`: `compute_dirty_set(previous, current)` rewritten with indexes:
  - `prev_by_id: HashMap<&str, &Neuron>`; `neuron_key_hash` computed once per neuron per side into `HashMap<&str, u64>`.
  - `incoming_signatures(tree) -> HashMap<&str, u64>` from one pass that groups synapses by `to` and sorts each group once; replaces the per-node `incoming_edges_signature` filter.
  - `contains` becomes a `HashSet<&str>` of current ids.
  - Downstream propagation uses `outgoing: HashMap<&str, Vec<&str>>` built once from `current.tree.synapses`; the BFS visits each edge once. The removed-neuron pass uses a previous-side `outgoing` map likewise.
  - O(N + E) plus the hash cost of the params, which is now paid once per neuron per hop.
- Once per hop: `FlowHost` holds `hop: Option<HopInputs { document_revision, snapshot: TreeSnapshot, tree_ref, dirty: SharedOwner<HashSet<String>> }>` set by `evaluate_cold_step_with_seeds` and read by `project_pending_widget_ids` (`pending_eval_widget_ids`), which today rebuilds tree, seeds, snapshot and dirty set a second time. `pending_eval_widget_ids` uses the cached inputs when `document_revision` equals the stored one; otherwise it builds once and stores them (so `sync` after a document edit pays one build, not one per caller).
- `document_revision`: a `u64` on `FlowHost` bumped at the single mutation choke point. At apply time grep the writers of `host_snapshot.widgets`, `host_snapshot.synapses` and `host_snapshot.layout`. If there are more than a handful, make the three fields private behind `document_mut()` (which bumps the counter) in the same patch (greenfield, no compatibility layer), so a missed writer is a compile error and not a stale cache.
- Seed hashing: `previous.seed_source().get(id) != current.seed_source().get(id)` compares whole dictionaries, which may carry mesh payloads. Replace with a stored per-seed 64-bit hash (same hasher as `node_hash`), compared first, full equality only on a hash match.

### Fix 3 (D): one TreeSnapshot per hop, moved not cloned

- `TreeSnapshot::capture_owned(tree: Tree, seeds: HistoryFoldIndex<String, Dictionary>) -> Self` moves both into the `SharedOwner`s; `capture(&Tree, &HashMap)` is deleted and its two callers (`evaluate_cold_step_with_seeds`, `project_pending_widget_ids`) switch to the owned form or read the cached `HopInputs`.
- `evaluate_cold_step_with_seeds` then evaluates against `snapshot.tree_source()` and `snapshot.seed_source()` (borrow) instead of the separate `tree` and `seeds`, drops the `tree.retire_cold()` and `seeds.retire_cold()` pair for the moved values, and hands the same `snapshot` to `begin_eval_publication` (already the case). `build_seeds` produces the `HistoryFoldIndex` directly, so no `HashMap` to index conversion per hop.
- `begin_baseline_publication` keeps the `SharedOwner` aliases, so the previous snapshot reaches `compute_dirty_set` by alias.

### Fix 4 (E): eval JSON owned once, aliased everywhere

- `FlowHost.last_eval_json: String` becomes `SharedOwner<String>`; `finish_preview_tick` aliases it into `state.eval_json` (no `clone()`), `painted_eval_json` becomes an enum `Painted::Live` (alias of `eval_json`) or `Painted::Merged(String)`, and `converged_eval_json` is an alias of the same owner on a converged hop with `keep_convergence`. Today the whole text is copied three times per converged hop.
- `merge_unanswered_eval_entries` only runs on unconverged hops with a non-empty converged text: keep the parsed converged map next to `converged_eval_json` (`converged_parsed: Option<Value>`, filled when the converged text is installed) so only the live text is parsed per hop, and skip the merge outright when the host's `pending_extension_evals` count is zero (no unanswered rows can exist).
- `build_channel_eval_json` stays whole-graph per hop (it is the published answer); the law counts `evalJsonCopies` only, ceiling 1 (the build itself).

### Fix 5 (F): no whole-document reserialization per render

- `flow_backed_node_graph_extras` (`FH/🌊️node-graph-extras`) currently serializes the document (`FlowSnapshotView` to JSON) and copies the eval JSON on every call. Add `FlowHost.document_json: RefCell<Option<(u64 document_revision, SharedOwner<String>)>>`; the extras take the alias when the revision matches and serialize once per revision otherwise. `eval_json`: use `session.lease_eval_json()` (the existing alias) instead of `to_string()`.
- The extras struct changes its three text fields to `Option<SharedOwner<String>>` (schema-first: the schema type is "shared text", encoders write the borrowed text; update the schema and every consumer in the same patch, no `String` shim).
- Memoize the node-graph body per `(document_revision, eval_epoch, status_revision)` in the plugin view builders so an unchanged render produces no patch. The tick already gates its republish on `census_moved`; this covers the other render triggers (selection, viewport, panels) that re-run the builder with an unchanged graph.

### Order and risk

1. Step 0 (census) and the hop law first, red against the current tree (the 28-node graph fails `statusTreeBuilds`, `dirtyPasses` and `snapshotCaptures` ceilings).
2. Fix 2 and `raw_dag_snapshot` linearization (pure functions, oracle-checked), then Fix 1, Fix 3, Fix 4, Fix 5 in that order, rerunning the law after each; the law is green only when all four ceilings hold at both sizes.
3. Highest risk: the `document_revision` choke point (stale cache) and the `SharedOwner` retirement accounting around `last_eval_json` (the original retained-allocation rules count each owner once, so the alias must go through `SharedOwner::alias`, never a raw `Rc`). Both are covered by existing retirement laws in `FH/🧪️tests/🔬️unit/🏁️cold-retirement`, which must stay green.
4. Verify natively per crate: `semio-os-flow-host` (flow host crate, name to confirm at apply time), the neural engine crate, then the generation3d preview-eval crate, which consumes the session.
