# 🧱️ Plan: a refused turn is a refusal, not a trap

Status: investigation by reading only. Nothing was built or run, and there is no edit list. It is larger than two hours: it changes the guest turn's commit model, both export families, the component bridge, the shard worker and the shell, and every step but the TS ones needs the compiler.

Roots used below:
- P = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`
- A = `🧰️framework/🔨️modules/🎭️actor`
- G = `P/⚛️reactor/🎟️context/🌉️call` (guest)
- B = `P/🌐️browser-bundle/🏗️materialization` (browser)

## 1. Where "trap" is decided

There are four layers. Each alone ends in "This plugin stopped".

| # | Place | Rule today |
|---|---|---|
| D1 | `B/🧵️shard-worker-source/📨️message-handler/🟦️.ts`, `catch` of the message handler | Every rejected handler calls `reportWorkerFault("handler", …)` (except a retryable lifecycle deadline). That posts `worker-fault` with `actorId`. `A/📮️shard-client/📬️request-transport/🟦️.ts` hands every `worker-fault` to `onActorTrap`, then `pluginActorTraps.trapped`, then `SET_PLUGIN_SUPERVISOR: "crashed"` (`…/🏛️ShellHost/🚀️plugin-lifecycle/🧱️lifecycle-state-and-install/🟦️.ts`). So even a typed `work-limit`, which the bridge survives, marks the plugin crashed. |
| D2 | same file, `terminalActor` | A `semantic` refusal is added to `terminalPollErrors` (bridge) and posts `trap`. `actor.terminalPoll` then rejects every later Grant and Envelope. |
| D3 | `B/🌉️component-bridge-source/🟦️.ts`, `poll` catch | `typed` is only `authority/work-limit` or `semantic`. Everything else, such as `unsupported-owner`, calls `originalSource.holdNativeRefusal`. `prepareExclusive` then throws `original-turn.native-return-refused` for ever, `issue()` refuses (`A/🎟️retained-turn/🟦️.ts`), `close()` refuses and `closeOriginal` throws `original-return-pending`. |
| D4 | `G/🎭️exports/🦀️.rs` `poll_wit`; `G/🦀️.rs` `dispatch_value_step` | The guest poisons itself (section 2), so the next turn is refused with `invariant-violated`, which D3 holds. |

`holdNativeRefusal` is right for: a thrown value without a receipt (a real wasm trap or a lost call), a foreign or non-conserving receipt (`receive`, `succeed`), and `succession-unproven`. Those are the corruption cases and must stay.

## 2. What is lost or left inconsistent

Work (`poll_wit`):
1. **Parked output.** `ORIGINAL_WIT_OUTPUT` is filled, then `return_original` or `walk_turn` (`P/🚪️io/🛂️authority/📤️return/🦀️.rs`, limits in `B/🪢️host-shim-source/🦀️.rs` `operation_reserve_return`) may refuse. Only the success arm takes the output. Afterwards `outputs_held()` is true for ever: every poll answers `busy()`, `admit_input_wit` returns the input, succession is refused and `close_wit` answers `blocked`.
2. **Committed state, undelivered answer.** By then `poll_kernel_turn` (`P/⚛️reactor/🔄️turn/🌀️poll-kernel-turn/🦀️.rs`) has run to the end: `publish_turn_result` committed the patch emission, finished the lifecycle turn, and the effects, presence flush and command-ingress status exist only in the parked value.
3. **Sticky semantic fault.** `dispatch_value_step` stores the failure in `value_fault`. `dispatch_step`, `dispatch_value_step`, the job producers and `admit_plugin_delivery_step` all refuse while it is set. Nothing retires it before close.
4. **Half-run turn.** An error from any `?` inside `poll_kernel_turn` leaves the earlier phases applied (retirement, openings, jobs, event dispatch, command ingress, typed operations) and drops the local `effects` and `dirty`.
5. **Consumed input.** `take_poll` has emptied the wire slot; `P/⚛️reactor/🧬️wit-bridge/🪢️bridge/🦀️.rs` `poll` has taken `STAGED_PAGES`, so the command page, cold-pair page and source pages are dropped on any error. The event is kept (`EventCrossing` hands it back to `PENDING_EVENTS`), so a "refused" request is silently replayed later.

Open (`admit_wit`, `admit_actor_input`, `admitActorContext`):
- `admit_plugin_delivery_step` turns a failed `ensure` or UI-arena admission into `value_fault`, so one refusal at open fences the actor for good.
- The bridge's `receiveContext` receipts it and throws `original-turn.context-refused` (survivable), then D1 marks the plugin crashed.
- An `instance-open` event refused inside `poll` can leave a half-open instance (lifecycle focus admitted, `finish_turn` not reached).

Close (`close_wit`, `close_owned`, `closeOriginal`):
- A `WorkLimit` on a close demand is thrown as `context-refused`. `closeOriginalActor` gets no `sourceClosed` answer, so the kernel stock is never returned.
- Retrying under the same stock cannot help when the demand is larger than the grant. `succession.advance()` asks for a successor only at low water or starvation, not on a refused demand.
- `close_wit` with a parked output (item 1) is `blocked` for ever.

The owned export family (`poll_owned`, `admit_owned`, `close_owned`) has the same shape and needs the same laws.

## 3. Required behaviour

- A refusal is a value: `{stage: open|work|close, kind, request, retryable, demand?}`. It is receipted like any turn and leaves the Source and the guest usable.
- Effects of the refused request: none. Other requests, instances and jobs: unaffected.
- A person-caused request (command page, `ui-intent`, staged form, open, close) gets one notice in EN and DE from the i18n configuration, chosen by stage and kind. No default language. Background causes (timer, wake, presence) get a log line only.
- Trap only for: wasm `RuntimeError`, a call that returns no receipt, a non-conserving or foreign receipt, `succession-unproven`, a producer report.

## 4. Order of steps

Each step is green on its own. Steps 1 and 2 come before any TS change: relaxing D1 to D3 while the guest still poisons itself only moves the trap one turn later.

1. **Guest: no parked output.** Move the return walk into the `prepare` closure that `poll_kernel_turn` already passes to `publish_turn_result`, so it runs before `commit_emission` and `finish_turn`, and a refusal hands the patches back. `ORIGINAL_WIT_OUTPUT` then only ever holds an admitted result. Same for the owned family.
2. **Guest: a refusal does not poison.** Split the classification in `G/🦀️.rs`: a refusal kind (`ValueRefusalKind` other than `InvariantViolated`, or a plain `Fault` from a producer) goes to a per-request refusal slot that is reported once and retired under the next turn's grant. Only a broken invariant goes to `value_fault`. Apply to `dispatch_step`, `dispatch_value_step`, job start and step, and `admit_plugin_delivery_step`.
3. **Guest: the turn is a unit of work.** This is the large step. Give the framework one `TurnUnit` with `commit` and `abort`, held by `poll_kernel_turn`, which every turn owner joins: staged pages and the event, command ingress, typed-operation continuation, effects and dirty surfaces, patch slots, presence, armed timers, spawned jobs, lifecycle focus. Document changes are events: stage them in the unit and append them to the store only on commit; `abort` drops them. Preflight demands (bytes, items, depth) before a phase mutates. A phase that cannot be undone (a host effect already offered) must run after the last point that can refuse.
   - On `abort` the refused request is consumed, not replayed: `EventCrossing` finishes with `None` for it.
   - A demand that only needs a later turn is `more-work`, not a refusal. A demand above the policy maximum is a refusal. Then a `WorkLimit` can never loop.
4. **Guest: close.** `close_wit` and `close_owned` report the unmet demand with the refusal. A close that cannot pay answers `blocked: true`, keeps its cursor and resumes. A single item larger than the maximum grant is a bug in that owner's `close_demand`: split it, and add the law per owner (`P/⚛️reactor/🔄️turn` receiving, extension and command ingress).
5. **Wire.** Add `stage`, `demand` and `request` to `actor-call-refusal` in the WIT and its schema first, then both decoders (`P/🖥️host/🧬️component-codec/🎟️retained-turn/🦀️.rs` `failure_from_wit` and the jobs twin). Check that the native host does not treat a `TurnFault` from a refusal as a dead actor; this was not read.
6. **Bridge (D3, D2).** In `poll`: any accounted `ActorCallRefusal` is received and thrown as a typed `OriginalTurnRefused {stage, kind, request}`; never `holdNativeRefusal`, never `terminalPollErrors`. In `closeOriginal`: a `work-limit` asks `succession.advance()` for a successor regardless of low water, then retries; still short returns `sourceClosed: false`. Remove the `typed` and `semantic` special cases and `isTerminalPollError`.
7. **Worker (D1, D2).** An `OriginalTurnRefused` is only `replyError`ed with a `refusal` field: no `reportWorkerFault`, no `trap`. Remove `terminalActor` and `terminalPoll` through `📬️request-transport` and `📨️messages`.
8. **Shell.** The plugin handle turns the refusal into the notice. `pluginActorTraps` stays for real traps.

## 5. Laws

One corpus `P/⚛️reactor/🎟️context/🧪️tests/🔣️refusal.json` with its schema, rows `{stage, kind, cause, expect: {reply, stateDigest: "unchanged", notice: {code, en, de}, nextTurn: "served"}}`, run by Rust, the bridge and the worker. Each law compares a state digest (document events, surface revisions, lifecycle table, pending patches, timers, jobs) before and after.

- **Open:** refuse UI-arena admission, `ensure` and `instance-open`. Expect a receipted refusal, no half instance, and the same open succeeding on the next turn with funds.
- **Work:** refuse (a) the return walk for bytes and for items, (b) a producer `UnsupportedOwner` from an encoder, (c) a fault after a document change was staged. Expect no new document event, no patch, `outputs_held() == false`, and the next poll served. Run (a) to (c) for both export families.
- **Close:** a demand above the current grant but below the maximum closes after succession; above the maximum it answers `blocked`, never traps, and every other actor keeps running; a closed Source returns its stock exactly once.
- **Still traps:** wasm `RuntimeError`, foreign receipt, non-conserving receipt, call without a receipt.
- **Oracle:** `B/🧪️tests/🧬️wit-lowering` already drives the real bridge over a jco-lowered guest with a WIT oracle. Extend it with the corpus rows. Its law "semantic poll rejects with `native-return-refused`" and `…/🛰️runtime-singletons/🧪️tests/actor-trap.test.ts` must be rewritten to the new behaviour.

## Open: an exchange for an instance or document the core does not have
Still a trap: the exchange looks the instance up before it reads the command (`🔀️plugin-exchange`, `find_instance` for the presence outcome). The host is kept from sending it (ab7333e017bc355d1, aa3cfb07400378c9a).
Thought on the reply: the command's `seq` is known before that lookup, so the exchange can answer it with the ordinary error frame (`in_reply_to: seq`, code `command.instance-unknown`, a sentence), skip every step that needs the instance (presence, manifest, pending effects) and retire the received command by its usual close path. Nothing per instance is created. To settle before building: who owns the retained exchange state of an instance that never existed.

## Open: an operation id used twice
Traced for under half an hour, not proven either way. No host-supplied command `seq` or operation id is checked for repetition on the way in, so an automatic resend would run the command again rather than die. The one duplicate refusal found (`💼️jobs` `start_job`, "job id already has an original owner") concerns jobs the guest itself spawns. **Not settled:** a tool gesture takes its authoring seed from the operation; if a repeated operation id yields the same requested edit id, the history refuses the duplicate identity (`MutationDag`), possibly after the edit is applied. A law should send one nudge twice under one operation id and expect two edits or one refusal, never a trap.
