# 🤝️ A command dispatched during a live tool run

## Fault
`advance_typed_operation_publication` returned whenever `InstanceExtensions::drive_turn` reported progress, so latest-wins commands and typed operations got no unit until the run paused, was cancelled or ended. A solve progresses in nearly every unit.

## Change
`MaintenanceCursors::extension_turn` remembers that the extension lane took the last unit. While a latest-wins command is pending or a mounted operation owes a guest step (`has_runnable_tool_operation`), an extension that took the last unit is skipped once. Without a waiting command the run keeps every unit it can use. An operation that only waits for the host's page acknowledgement does not count as waiting.

## Why the alternation is safe
- State: one plain `bool` beside `mounted_genesis_turn`. It owns nothing, so close and retirement ladders, retained-size laws and staged initialization are not affected (`MaintenanceCursors` is built by `new()` only). It resets itself: the first unit without a waiting command or without a run rewrites it. A stale `true` costs at most one extension unit.
- Both lanes advance: the run takes at most every second unit beside a command, the command at least every unit the run yields. The local query and genesis lanes below toggle only when reached, so they cannot resonate with this flag.
- Receipts: a call runs either an extension unit or a command unit. A held run receipt still returns early at `holds_receipt` without touching the flag, so two receipt families are never produced in one unit.
- Fuel and budget: unchanged per unit. The stall witness counts attempts against one operation and sees no additional ones.
- The loop of `plugin_continue_typed_operations` ends on a run receipt as before; a silent command unit before it shares the turn.
- Edits during a run: `drive_tool_run_turn` runs `watch_tool_run_generations` before it steps or finalizes, so the next run unit after a published edit restarts (`Restart`), refolds or rebinds. Freezing runs still refuse local emits at dispatch.
- Edits during finalize: a publication that became stale is refused by the store ("batched publication became stale before commit"), which the run contains as a rejected publication. A remote edit already takes this path.
- Time travel shares the extension lane. It returns `true` only for a receipt or an empty grant, so its behaviour is unchanged.

## Tests
- `tool_run_and_a_waiting_command_take_the_units_in_turn` (`🧪️tests/🔬️tool-run-part-1/🔌️integration-seams`, crate `semio-plugin-tests-13`, fixture key `commandLane`): a live toy run plus a mounted window-config publication. The operation is mounted directly, because `ToyRunApp` registers no command; the dispatch path is covered by the mounted cases.
- wfc3d `a_camera_turned_during_a_solve_stays`, `a_seed_changed_during_a_solve_restarts_it_over_the_new_document`: bound is four times the turns on an idle editor plus `heldTurns`.
- No third-party twin was added for the alternation: it is a scheduling order with no external implementation to compare against.

## Status
Written to the live repository and to `~/.cache/semio-wfc/tree2` on 2026-12-24, 17:42. Not compiled or run by the author of the change; the wfc3d run is started by the coordinator.

## Missing last slot after wfc3d-6
- Unit order without a waiting command is unchanged. The command seen by the lane is the run's own: every editor dispatched its stored result (`commit-fill`) when the final tick was staged, not when it was delivered (3d and 2d `publish_part`, grid2d and grid3d `finish_success`/`stop`, bitmap `publish_tick`).
- Before the change that command starved until the run completed, so the order was accidental. With a fair lane it lands while the final keyframe is still being received, and the preview, which paints the live tick over the stored result, shows the tick before (95 of 96 slots). `finish()` then waits 32 turns, which the receiving evidently exceeds. That the tick is late and not lost is read from the code, not measured.
- Correction: each job dispatches its stored result in the step that follows the delivery of its final tick. All five editors had the same order. Job laws that expected the effect at the finishing step now drive until it appears; the wfc3d mounted `finish()` requires the picture to hold the result as soon as it is retained.

## Two close failures in grid2d-5 (open)
Read from the log and the code; no fix written, nothing run.
- Both tests close while a command is in flight: `collapse_selected_…` returns from `until` in the turns in which `commit-fill` was only just admitted (the result now follows the final tick); `the_mounted_preview_…` closes right after `change-seed` moved the revision, which before the fair lane happened only once the run had ended.
- Failure 1: `GrantedMounted` calls `ArtifactReplayPreparationRetirement::close_step` while its cursor has a pending receiving recovery (`🏪️store/🔁️replay/🎮️operation/🦀️.rs:258`). `granted_retirement_step` recovers only when `requires_receiving_recovery` says so, which for Artifact, Config and Draft forwards to the preparation's `has_pending_receiving_recovery`. To find: the preparation that wraps the replay and does not forward it (`♻️lifecycle`, `🧬️snapshot-clone` and `❄️cold-apply` answer `false`).
- Failure 2: rung `CancellationSlots` idles because `cleanup_slot` never completes: one lease is still held after every earlier rung is empty. The holder is not identified.
- A person can close a document at that moment, so both count as reachable until shown otherwise. They are close-ladder faults that the fair lane makes easier to reach; whether they occur without a live run is not tested.
- The two tests stay unchanged: they are the reproductions. Letting them settle first would hide the faults.

## Close failure 1: cause found by reading (not yet run)
`PendingArtifactStorePublication::requires_receiving_recovery` (`🧩️composition/📬️publication`) answers `false` for the ephemeral publications (`Presence`, `Transient`), and `ArtifactEphemeralOneItemPreparation` has no recovery port at all. The native transient preparation holds an `ArtifactDerivedOperation`, whose replay cursor keeps a native receiving frame from the moment it starts closing. `GrantedMounted` therefore calls the plain close and is refused. The stored result of a fill run is a transient publication, so this is a close (or reload) in the moments after a solve.
Correction prepared: recovery port on the ephemeral preparation and publication, implemented by the native transient preparation, and both arms in `PendingArtifactStorePublication`.

## Close failure 2: lease holders, by reading
`CancellationSlots` needs the issuer to hold the only alias of the registry, so any live lease object stalls it, occupied slot or not.

| Takes | Holder | Gives back |
| --- | --- | --- |
| `🎮️command/📥️admission` `admit_original_lease` (keyed) | pending latest-wins command; moved into the mounted operation (`…inline-interaction-and-latest-wins:185`, `⌨️typed-command:357`) | pending close, or the operation's `lease_retirement_step` once `lease_retirement_ready` (stage `Retiring`) |
| `🧵️instance/📨️dispatch/🎟️producers:226` | `OriginalToolLeaseAdmission`, then the reserved permit or producer (`ReservedLease`) | `ReservedLease::retire_step`, or the admission's `retirement` |
| `🧵️instance/📄️docs/🖼️render:178` | media export preparation, then `ActiveMediaExport` | media export close rungs |
| `🧵️instance/🧷️command-routes/🚦️actions:730` | `AgentLanePreview.lease` | its `close_step` |
| emission admission | mounted operation | as the first row |

- Test 2 (run live, `change-seed` published, close) passes only through the first row. A tool run takes no lease.
- The fair lane does not give any owner a different release path: it skips the extension lane, and the close ladder is driven by `close_step`, not by `advance_typed_operation_publication`. So a skipped run unit at close time cannot keep a lease.
- Open candidates: an operation removed or parked before `Retiring`, or a superseded pending command. The trace decides.

### Cause 1 proven in small (2026-12-24, 23:45, tree2)
`semio-plugin-transient-publication --lib`: 3 passed. The new law `a_close_recovers_the_retained_receiving_frame_of_an_ephemeral_preparation` shows, for a transient and a presence base, that the plain close is refused while the producer holds a receiving frame and that the close is clean after the recovery. The two arms in `PendingArtifactStorePublication` are compiled but not exercised by a law (they need a mounted app); the grid2d reproduction covers them. Ported to the live repository: `🏪️store/🫧️ephemeral` (port and `Cargo.toml`), `🔌️plugin/🫧️transient` (implementation, `Cargo.toml`, law, fixture), `🔌️plugin/🧩️composition/📬️publication` (arms). Live is not built.
