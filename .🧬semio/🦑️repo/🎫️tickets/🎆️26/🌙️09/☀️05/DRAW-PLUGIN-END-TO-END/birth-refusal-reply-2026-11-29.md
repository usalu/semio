# Refusing a malformed action before it holds the operation source (2026-11-29)

Paths are under `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/` (`P`) unless stated.

## Where things happen today

| Step | Place |
|---|---|
| Source reserved and a turn issued for every poll | `🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🟦️.ts:74` (`requireStock`), `:86` (`issue`), called per turn by `#stock()` `:199`; a failed turn is held with `#hold` `:201` / `holdNativeRefusal` `:81`, and `issue` refuses to continue while a native refusal is held `:86` |
| Action args parsed into a command | `✏️s/…/✏️editor/🖥️play-app/🦀️.rs:257-260` (`command_from_action`, staged `original_fault`), decode in `🌉️args-bridge/🦀️.rs` (`invalid_args`) |
| Birth fault raised | `P/📜️declaration/👷️job/🎮️command/🧬️op-binary/🦀️.rs:56` (`BIRTH`, `Err(fault)` returned as `OriginalTurnFailure`) |
| Turn failure becomes a trap | `P/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/📨️message-handler/🟦️.ts:253` (`reportWorkerFault("handler")`), then `🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📬️request-transport/🟦️.ts:47` (`worker-fault` → `onActorTrap`) |
| Host refuses before anything crosses | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts:198-204` (`undeclaredActionDiagnostic`, `refuse("undeclared-action", ..)`), refusal vocabulary `🏛️ShellHost/🎯️input-ledger/🟦️.ts:99,137` (`dispatch-failed` exists) |

## Laws that pin today's behaviour

- `P/🎮️command/🎟️typed/🏃️runtime/🦀️.rs:86` `declared_action_bridge_refusal_keeps_the_apps_fault_and_returns_every_owner`: a staged app fault is the producer's turn failure.
- `:114` `producer_failed_mid_production_reports_its_fault_and_closes_to_terminal`.
- `:95` my `a_malformed_birth_fails_its_own_turn_and_the_next_valid_command_settles_through_the_same_caller` (consistent with both; not run).
- `P/🧪️tests/⏱️retryable-lifecycle-deadline/🟦️.ts:63` `expect(trapped).toBe(!row.eligible)`: every non-retryable turn failure is a worker fault. Pins the handler path above.

## Option A: refuse in the host before it crosses (no recovery needed)

The shell input funnel already resolves the declared definition (`app.actions`, `declaredProgramCommandV1`) and refuses before `plugin.handleAction` reaches the worker, i.e. before `requireStock`/`issue` of any turn. `ActionDefinition.args` (`🧰️framework/🔨️modules/🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts:53`, `ActionArgDef` `:28`) carries the typed argument declarations. A check at `input-funnel:200-204` that every declared required argument is present and of the declared scalar type, answering `refuse("dispatch-failed", "missing argument layerId")`, never touches the source, changes none of the pinned laws (it adds an earlier refusal; the producer law and the trap law stay true for what still reaches the guest) and reuses the existing refusal reason.

Limits found:
1. Only declared schema errors are caught; semantic decode failures inside the app (unknown enum value that the schema allows, cross-field rules) still reach the guest and trap. A guest-side reply channel (Option B) is still required for full coverage.
2. The layer tree has ONE drop binding (`moveLayer`) and the catalogue drop reuses it with a `kind` payload that the args bridge routes to `dropLayerKind` (`🌉️args-bridge/🦀️.rs:122`). Declared args of `moveLayer` require `layerId`, so Option A would refuse every catalogue drop. It needs the manifest to declare one drop verb whose arguments are a union (or two bindings), which is a change in the manifest that the peer ticket ARTIFACT-PANELS-HOLD-ONLY-THE-ARTIFACT-TREE is editing right now.
3. Other entry routes (MCP agent route, guest `dispatch_action`, keybindings) must call the same validator; the funnel alone is not the only crossing.

## Option B: reply channel after birth

Needs the guest to return the birth fault as an `Error{in_reply_to}` frame (the channel `action-guest-refused` already uses, `🌐️browser-bundle/🎯️action-handoff/📤️publication/🟦️.ts:210,260`) and to settle the held source/producer in the same turn so `issue` (`retained-turn:86`) is ready for the next turn. That changes the producer contract pinned by `runtime/🦀️.rs:86` (a birth fault is a turn failure) and the job area owned by the stall agent (`🧵️job/👷️worker`), so it is design only here.

## Decision

Stopped at design. Option A is implementable and safe for declared-schema errors but its manifest precondition (point 2) belongs to the peer ticket's manifest work, and its validator belongs in the framework funnel next to code other agents are touching. Proposed order: (1) peer ticket gives the layer tree drop one declared verb with a union argument shape; (2) a funnel validator with a TS law (missing required arg → `dispatch-failed`, no `handleAction` call); (3) Option B only if semantic decode faults still trap. Nothing implemented, no build, driver table unchanged.
