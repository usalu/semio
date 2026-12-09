# Commit Ingress Spin (~4.2 s between Tick and Commit), 2026-12-06

Source: `🗑️generated/timeline-x13/timeline.txt` (guest console, ms since edit began).

## Measured facts

- Tick = op 448 `patchNode`. Worker stage with a refused job pending admission from ~0.38 s; admitted ~0.9 s; typed-op continuation runs silent units (sources `typed_operation`) until the slot census shows `live=0/64` at 1.866-1.95 s. That earlier wait is the real re-solve and is legitimate.
- The Commit page arrives at the guest at 1.904/1.910 s (turns with `events=1`, ~1.2 KB). Turns 931/932 are heavy (137 ms, 147 ms) and then every turn is cheap.
- 1.953 s to 6.151 s: 1501 consecutive turns (`streak=1..1501`), ~330 turns/s, median 1.6 ms guest time per turn, `sources=["command_ingress"]` only, `effects=0`, `contended=false`.
- Exactly one `plugin_exchange entry ... command=true` per turn (1712 entries / 1501 turns). `exchange_generic` (`⌨️command-ingress-turn/🦀️.rs:193-200`) re-runs the step loop while the step "paid" (`ledger.step` returns `cost != [0;5]`); one entry per turn means every exchange spent ZERO fuel and ZERO retained stock. So the command is waiting, not decoding.
- `typed-operation slots live=0/64` for the whole window (first `live=1` at 6.151). No typed operation exists yet: the Commit has not been dispatched. The `continuation units` trace is absent (typed_units=0) except 1.952 and 6.151.
- Host-side gaps: only 3 gaps >100 ms in the window (139, 148, 115 ms) and none that look like a job batch. No Background re-solve job runs in this window. So the priority-inversion theory (command on Interactive starving ISOLATED_JOB_STEP_LANE=Background steps) is NOT supported: the command does not wait on a job here. (Structurally the command continuation does hold the `command-ingress:<actor>` lane for its whole life, `🚚️handle-turn-drive/🟦️.ts:~455-540`, so a Background step batch queued behind it could not run; it is simply not what is being waited on.)
- At 6.151 the command dispatches (first `live=1`, `continuation units=1`), op 512 appears Worker/refused-job-pending (same shape as op 448 early). That second state is the normal start of the Commit's own re-solve.
- No external trigger at 6.15: no events, no timers, no acks (`events=0`). The unblock is internal guest state.

## What it is waiting on (narrowed, not proven to the exact line)

The retained generic command is parked before dispatch in the scrub/typing admission chain with a zero-cost quiet return. The only candidate in that chain that matches (scrub Commit, `original_scrub_dispatch` admitted, tool follow holds a retained press read) is:

- `🧵️instance/🧾️typed-operations/📥️staging/⌨️typing/🦀️.rs:43`: `if follow.reads_presses(..){ self.as_render().follow_before_writer(cx,"scrub")?; return Ok(None) }`. The `ToolSettlementUnit` result is discarded; when the follow step spends nothing, `follow_before_writer` (`🖼️render/📥️staging/🛠️tool-machine/🦀️.rs:272-287`) notes the gate `tool-settlement:press-follow-unspent`, and the command answers a silent turn. The same family as `browser-command-stall-residual-2026-12-06.md` (same open question: which follow step returns without spending).
- The follow is also advanced by the live maintenance pump in the `lifecycle` phase (`🪜️entry-lifecycle-and-retirement/🦀️.rs:122-139`): a maintenance step is a multi-turn job-session state machine (`⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/🦀️.rs:96-166`: rejected/admit, step, outcome-ack, resume, terminal close, each `return Ready` = one turn; the doc at `⌨️command-ingress-turn/🦀️.rs:9` says about 46 turns per step). `COMMAND_MAINTENANCE_WAIT_TURNS=8` should then repeat the pump up to 32 times per turn while the command waits, but the 1.6 ms turns show it does not (it breaks on `!stepped?` or `retirement_should_yield`). A long follow walk (the Tick left a large press ledger) therefore advances at roughly one micro-state per turn: 1500 turns is about 32 maintenance steps at 46 turns each, ending when the follow publishes (phase 7) and releases the press read. The Tick command spun the same way for ~0.25 s (208 entries) with a shorter ledger. This explains duration scaling and the absence of any timer/lane trigger.

Hypothesis (most likely): slow multi-turn maintenance progress of the tool follow, which the writer waits on, with the spend invisible to the command ledger because it happens in the lifecycle phase; not a deadlock and not lane priority inversion.

## Clean fix (recommended, not implemented: not provable without a browser run)

1. Make the follow progress inside the command's own turn: `follow_before_writer` already drives `tool_overlay_retirement_step`; when it reports `Unit::Advanced` the scrub path (typing/🦀️.rs:43) should loop `step_until_slice` (as `⌨️command-ingress-turn/🦀️.rs:103` does) instead of one step per turn, and the maintenance repeat (`🪜️entry-lifecycle-and-retirement/🦀️.rs:127-137`) must not break on a pump that merely returned `Ready` mid-session. That collapses ~46 turns per maintenance micro-step into one turn.
2. Report quiet command turns as paced, not `more-work`: while the only source is `command_ingress` and the ledger says quiet for N turns, the host drain (`handle-turn-drive/🟦️.ts:~540`, `COMMAND_CONTINUATION_BURST_MS=15000`) spins at macrotask rate for 15 s; lower the burst for quiet-and-unobservable turns (e.g. 250 ms) so the rest of the actor (UI, Background job lane) is not starved.

## Implemented (diagnostic only; compiles, `cargo check -p semio-plugin-reactor-turn` clean)

`⌨️command-ingress-turn/🦀️.rs` `exchange_generic`: a quiet command turn now prints `[TRACE] command silent turns=N instance seq <silent gate text>` at every power of two from 64 (same pattern as `typed-operation silent`). One browser run with `SEMIO_RUNTIME_DIAGNOSTICS=1` then names the gate (`tool-settlement:press-follow-unspent` or another) and settles the hypothesis before fix 1 is written with a fails-before/passes-after test.

## Touched files

- `C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\🔌️plugin\⚛️reactor\🔄️turn\⌨️command-ingress-turn\🦀️.rs` (one trace line in `exchange_generic`)
- this note

## Static path of the parked Commit

`exchange_generic` now calls `StepContext::clear_silent_gate()` right before every `plugin_exchange_turn` attempt, so `[TRACE] command silent ...` reports the gate of this command's own turn. Every quiet early return below notes `cx.note_silent_gate("<area>#<name>",None)` (first gate wins). Only gate notes were added; behaviour is unchanged. All paths below `<plugin>` live under `🧰️framework\🛍️products\💻️os\🔨️modules\🔌️plugin`.

### Path (decoded manifest `Command` such as `patchNode`)

1. `command-ingress-turn:exchange_generic` -> `plugin_exchange_turn` -> `plugin-exchange:plugin_exchange` (result pages, command ingress advance, manifest step, dispatch capture).
2. `manifest:OriginalDecodedPluginCommand::advance_manifest_step` (receive bytes, metadata, projection, surface refresh, `begin_dispatch` input refusal, then `handle_command`; `step_slice` / `retirement_slice` are the shared quiet exits).
3. `plugin-app-impl:handle_command` (host event route capture) -> `actions:dispatch_command`.
4. `dispatch_command`: `host_events.resumes.in_flight`, `action-ingress:stage_action_source` and `loan_source` (a not-ready ingress record of another action parks every later command, prime suspect for the Tick-then-Commit stall), original typing (`prepare_action_typing_before` / `prepare_action_tool_dispatch`), original emission, `prepare_original_action_source` -> `typed:OriginalTypedCommandSource` (`produce_action`, `admit_wire`, `qualify_action`), `drive_original_typed_command` -> `typed-command:dispatch_typed_command_inner` (source admit, metadata capture, typed operation slot `admit_typed_operation_slot`, operation capture, handoff, receipt).
5. The action variants take `plugin-app-impl:handle_action_invocation` -> `members:handle_action_invocation` -> `actions:dispatch_action` / `dispatch_action_received`; direct typed tags go through `handle_response_action` and `capture_original_direct_tool_tag`.

### Gates added

- `exchange#`: `result-pages-busy`, `command-ingress-pending`, `manifest-step-pending`, `media-in-pending`, `dispatch-capture-pending`, `load-archive-pending`, `merge-archive-pending`
- `manifest#`: `step-slice-yield`, `step-slice-spent-nothing`, `retirement-slice-spent-nothing`, `retirement-slice-yield`, `surface-refresh-admit`, `surface-refresh-pending`, `dispatch-capture-receiving-open`, `receiving-advance-pending`, `metadata-advance-pending`, `revision-capture-unpaid`, `projection-advance-pending`, `action-surface-refresh-pending`, `command-surface-refresh-pending`, `dispatch-pending`, `receiving-close-pending`, `wire-close-pending`, `take-result-pending`
- `handle-command#`: `host-event-route-pending`, `dispatch-pending`
- `handle-command-frame#`: `host-event-route-pending`, `preview-pending`
- `handle-action-invocation#host-event-route-pending`
- `handle-response-action#`: `host-event-route-pending`, `pending-typing-direct-tag-pending`, `pending-typing-tag-settled`, `typed-command-closing`, `tool-tag-dispatch-settled`, `direct-tag-pending`, `direct-tag-settled`, `typed-action-pending`, `typed-dispatch-pending`
- `action-invocation#`: `source-capture-pending`, `dispatch-pending`
- `command-route#`: `host-events-resume-in-flight`, `stage-source-pending`, `loan-source-pending`, `control-pass-tool-dispatch-pending`, `typing-before-pending`, `typing-tool-dispatch-settled`, `production-source-pending`, `reserved-typing-before-pending`, `reserved-tool-dispatch-settled`, `example-typing-before-pending`, `example-tool-dispatch-settled`, `tool-dispatch-pending`, `tool-dispatch-settled`, `action-source-pending`
- `action-route#`: `stage-source-pending`, `loan-source-pending`
- `action-received#`: `host-events-resume-in-flight`, `emission-abandoned-close`, `control-pass-tool-dispatch-pending`, `typing-before-pending`, `typing-tool-dispatch-settled`, `production-source-pending`, `late-typing-before-pending`, `late-typing-tool-dispatch-settled`, `tool-dispatch-pending`, `tool-dispatch-settled`, `action-source-pending`
- `emission#close-pending`, `direct-tag#`: `admit-pending`, `qualify-pending`; `typed-action#`: `admit-pending`, `produce-pending`; `action-source#`: `admit-pending`, `select-argument-pending`; `typing-before#advance-pending`
- `action-ingress#`: `loan-source-unpaid`, `capture-foreign-unready-record`, `capture-foreign-pending-ingress`, `capture-grant-unpaid`, `stage-backing-yield`, `stage-backing-not-admitted`, `stage-foreign-unready-record`, `stage-foreign-pending-ingress`, `stage-capture-grant-unpaid`, `stage-caller-loan-pending`, `stage-no-vacant-slot`, `stage-record-receive-unpaid`, `receive-unpaid`, `receive-caller-loan-pending`
- `typed-dispatch#`: `source-admit-pending`, `receipt-advance-pending`, `metadata-capture-pending`, `operation-slot-unavailable`, `operation-capture-unpaid`, `handoff-pending`
- `typed-source#`: `select-argument-unpaid`, `admit-construction-unpaid`, `metadata-caller-loan-pending`, `metadata-construction-unpaid`, `command-caller-loan-pending`, `produce-record-pending`, `produce-caller-loan-pending`, `producer-closing`, `producer-admit-pending`, `producer-advance-pending`, `producer-take-pending`, `qualify-record-pending`, `qualify-in-flight`, `qualify-admit-pending`, `wire-catalog-record-pending`, `wire-admitting-in-flight`, `wire-qualification-in-flight`, `wire-command-admission-pending`, `wire-qualification-admit-pending`, `receipt-emission-admit-pending`, `receipt-construction-closing`, `receipt-forward-unpaid`
- `typing-pass#`: `retire-previous-pending`, `close-row-pending`, `close-receipt-pending`

Reading hints: `action-ingress#stage-foreign-unready-record` / `capture-foreign-unready-record` mean an earlier (Tick) action record is not ready and carries another action name; `typed-dispatch#operation-slot-unavailable` means no typed operation slot is free while the Tick operation is retained.

### Touched files (all under `<plugin>`)

- `⚛️reactor\🔄️turn\⌨️command-ingress-turn\🦀️.rs` (clear before each attempt; crate `semio-plugin-reactor-turn`)
- `⚛️reactor\🏃️runtime\🔄️exchange\🔀️plugin-exchange\🦀️.rs` (`semio-plugin-runtime-exchange`)
- `⚛️reactor\🏃️runtime\🎞️command\📥️custody\🛂️manifest\🦀️.rs` (`semio-plugin-reactor-core`)
- `🧵️instance\🔌️plugin-app-impl\🦀️.rs` (`semio-plugin-instance-app`)
- `🧵️instance\🪢️members\📥️staging\📨️action-dispatch\🦀️.rs` (`semio-plugin-instance-members`)
- `🧵️instance\🧷️command-routes\📥️staging\🚦️actions\🦀️.rs` (`semio-plugin-instance-commands`)
- `🧵️instance\🏪️stores\📥️staging\📮️action-ingress\🦀️.rs` (`semio-plugin-instance-stores`)
- `🧵️instance\📨️dispatch\📥️staging\⌨️typed-command\🦀️.rs` (`semio-plugin-instance-dispatch`)
- `🧵️instance\🧾️typed-operations\📥️staging\⌨️typing\🦀️.rs` (`semio-plugin-instance-typed-ops`)
- `🎮️command\🎟️typed\🦀️.rs` (`semio-plugin-command`)

`cargo check -j 4 -p <all ten crates>` finishes clean (warnings only, all pre-existing). Source-shape tests under `🧪️tests\🔬️app-typed-command-full-operation` that slice `dispatch_typed_command_inner` were not run.

## Named gate (main session, r16 browser run)
- r15 (gates only in the scrub routes): still `gate=none`.
- r16 (gates along the whole command path, cleared per attempt): every quiet Commit turn reports `handle-command#host-event-route-pending` (`🧵️instance/🔌️plugin-app-impl/🦀️.rs` `handle_command`).
- So `HostEventRoutingCtx::capture_original_host_event_route` (`📨️dispatch/📥️staging/📣️host-event-routing/🦀️.rs`) returns false: either the shared command lease (`claim_original_command_scope`, `Lease::arbitrate`) is not granted, or `routes.capture` is pending.
- r17 notes which one: `Lease::wait_reason` (`lease-other-holder`, `lease-other-holder-queued`, `lease-source-pending`, `lease-behind-queue-head`, `lease-unpaid`, `lease-decoder-unbound`) or `host-route#capture-pending`.
- The lease is released on a command's `Ok(Some(_))` (`settle_command_lease`) or by the idle release in the lifecycle step (`plugin-app-impl` `release_idle`), which runs only after the early returns above it (tool operations with publication or retirement receipts, reserved commits, host events).

## Root cause and fix (main session, r17–r19)
- r17: the lease is free but `shared_pending` is true (`lease-source-pending`). r18: the only true term of `shared_command_source_pending()` is `tools.original_tool_follow` (`shared-source-pending:tool-follow`). The Tick's tool follow (the preview retirement of the press) keeps the shared command source pending. The parked Commit never drives it; only maintenance does, one micro-step per job session (about 46 turns each), so about 1500 quiet turns and about 4 s.
- Fix: `VcsArtifactApp::capture_command_host_event_route` (`🧵️instance/📥️staging/🏗️ctx-builders/🦀️.rs`). While the follow is the only pending shared source (`LifecycleRef::shared_command_source_pending_only_follow`, `🏁️close-maintenance/📣️host-event-routing/🦀️.rs`), the command's own turn drives `follow_before_writer` in a slice-bounded loop. It stops on yield, on cancellation or on an unspent step. All six command, action and response routes in `🔌️plugin-app-impl/🦀️.rs` claim through it.
- Law: `a_command_parked_only_behind_the_tool_follow_drives_it_on_its_own_turn` (tests-01, 28/28 pass).
- Browser, r19 (Node ridge X 4 → 5.5): no silent-turn streak at all. Readback in 4.1 s (r16–r18: 6.6–9.2 s). The field shows 5.5 after 2.2 s (r13: 4.4 s; before the lane fix: 18.6 s).
- Diagnostics kept, all first-wins silent gates: the command-path gates, `Lease::wait_reason`, `shared_command_source_pending_reason`, and the `command silent turns` trace.
