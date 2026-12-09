# Close-cleanup soft refusal on a finite stock (Dec 07): findings, no code change landed

## Status
No source change landed. The exact unfunded step is not proven, and a typed fault would regress the Puzzle (see Constraints).

## Where the loop lives (read from source)
Close path: `plugin_step_close_cleanup` -> `RuntimeCloseCleanupJob::advance_source` (`reactor/runtime/staging/reactor-lifecycle/cleanup-pumps`) -> `runtime_drain_maintenance_source`, the result-page close, the maintenance pump close, `surface_contexts`, then `mounted_owner_close_step` -> `close_ladder_step` (`instance/plugin-app-impl`, `instance/close-maintenance/close-ladder`).

Sites that answer zero progress with no fault when a quoted demand does not fit the grant:
1. `original_lifecycle_step` and `original_lifecycle_effect_step_at` (`ownership/failure`): `if !plugin_grant_funds(demand, grant) { note_silent_gate("lifecycle:quote-unfunded"); return Ok(Progress(default)) }`. `grant` is the policy loan intersected with the Source remainder. This matches the "lifecycle" more-work source in the diagnostics.
2. `runtime_drain_maintenance_source`: when `grant < demand` it returns `AwaitingInput`, which `runtime_close_stall_verdict` reads as `ExternalWait` and clears the stall debt. No zero-progress fault ever fires. This one is independent of the stock: the loan is the fixed `mounted_policy.close` and is never widened by `covering_grant`.
3. `close_owned_stores_step`: same silent `Progress(default)` when `grant < demand`.
4. `MountedOwnerTurnV1::admit` returns `None` (`AwaitingInput`, also `ExternalWait`) when the grant has zero items.

The close ladder demands that scale with the document are `OwnedStores` (document store disposer), `DocumentArchive`, `StoreReplacement`, `WindowRetirements` and the typed-command rung. Which of them exceeds the remainder at 32,191 items was NOT identified. Guest phases and silent gates are invisible without a component rebuild, and no native reproduction was possible.

## Why no reproduction test landed
- The fem2d editor crate (`semio-s-artifact-fem-2d-editor`, the natural 513-node AddNode fixture) fails the pre-compiler source-boundary gate: 29 of 32 files, 269,916 of 262,144 bytes. This is not from my change. No native test in that crate can run until it is split.
- `repo test-rust` on that crate spent about 10 min cloning the 184,928-entry snapshot lane and then failed on the boundary gate. No test result was obtained.
- I added and then reverted a `retire_under(grant, turns)` fixture helper and a 513-node close test. Both are removed, so the tree has no stray edits from this run.

## Constraints on the fix
- A typed fault from the guest close (an `admit_supply`-style `OwnershipLimit`) reaches the bridge as a held native refusal: `OriginalStockSuccession.#cross` and `poll` call `source.holdNativeRefusal(failure)`, and `issue()` then throws `source-not-ready`. The Source dies instead of requesting a successor. `succession.refusal` is only the bridge's own deferral reason for a refused successor draw. So a typed fault is correct only when no stock could ever fund the step (the retained-parser case). It is wrong here, because a fresh tenure (65,600 items) funds the close.
- The host contract has no channel that lets a guest say "stock-short, renew me". Declaring one means a new schema-first outcome in the actor-input and poll result wire (`retained-turn/schema`), the guest, and the bridge, and then a component rebuild (2 h). I did not invent a parallel channel.
- Widening every unfunded close loan at the shared choke point (like `covering_close_grant` in `mounted_owner_close_step`) is plausible but unverified. It would touch the receipt-fits-ceiling checks of every lifecycle step, so I did not do it blind.

## Recommendation
1. Keep the bridge starvation detector (`OriginalStockSuccession.observeTurn` and `starvationTurns`). It is the only working renewal path today. It is NOT redundant.
2. Next step, needing one component rebuild: surface the silent gates at close (print `silent_gate_text()` when a close turn returns zero progress under diagnostics). That names the exact rung and axis in one run.
3. Then fix the identified rung proportionally (page or batch its release, as with the retained-parser fix) or widen its loan with `covering_grant` capped at the remainder. Give `runtime_drain_maintenance_source` the same covering widening and make its unfunded answer a counted `Progress(default)` instead of `AwaitingInput`, so the stall verdict can fire.
4. Only after a schema-first `stock-short` outcome exists, add a typed refusal. Then the detector becomes defence in depth.
