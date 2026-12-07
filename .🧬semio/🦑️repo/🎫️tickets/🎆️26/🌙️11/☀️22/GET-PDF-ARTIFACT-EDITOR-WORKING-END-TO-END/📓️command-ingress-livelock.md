# Command ingress livelock: native reproduction and findings

## Status

Root cause found and fixed in the framework (see "Root cause and fix" at the end). The text below is the history of the investigation.

## Native reproduction (new, in tree)

Two laws in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️unit/📝️registered-edit/🦀️.rs` (crate `semio-s-artifact-stdio-pdf-pdf17-registered-edit-tests`), plus a dev-dependency on `semio-plugin-reactor-jobs` in that crate's `📦️packages/🦀️rust/Cargo.toml`:

- `mounted_pdf_shell_commands_settle_in_bounded_turns_however_many_precede_them`: the real `PluginRuntime` reactor turn loop (`pdf17_shard_host`, `shard_turn`), all window surfaces mounted and acknowledged, then per edit one `noteShellCommand` action plus one public `set-info-field` command. Each is a paged `AppCommand::Command` (wire frames through `CommandBatchDriver`, one page per turn, patches acknowledged, reserved spawn-jobs driven to `JobCompleted` like the host's `driveSpawnedJob`). Asserts each command completes and settles within 256 turns and leaves no live typed-operation slot.
- `mounted_pdf_refused_commands_leave_no_spinning_lane_for_the_next_command`: the coordinator's refusal case. Per round `set-page-rotation 45` or `insert-text page 99`, then `noteShellCommand`, then a valid `set-info-field`, same bound.

Run: `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml" -p semio-s-artifact-stdio-pdf-pdf17-registered-edit-tests -- mounted_pdf_ --test-threads=1 --nocapture` (env `SEMIO_LANGUAGE=en SEMIO_REPO_SEAL=live SEMIO_SOURCE_SNAPSHOT_MODE=on SEMIO_OFFLOAD=never RUST_MIN_STACK=67108864`). Run the two tests separately: a panic in one leaves the UI arena borrowed and the next fails with `UI arena descendants remain borrowed`.

## Result (run 7, reserved jobs driven)

Turns per command (note, edit pairs): `4/14, 5/11, 4/17, 4/12, 88/13, 4/12, 4/11, 94/12, 172/156, 212/145, 223/12`, then the 12th `noteShellCommand` (after 22 commands) stays `CommandPending` for the whole 256-turn bound with the app otherwise idle (`live=0` typed-operation slots, no pending typed operation, `original_command_scope.is_idle()=false`, `action_source=true`). This is the browser symptom: a retained command that answers `more-work` and `command-pending` with no events. It is not slot saturation.

Observations:
- Cost is not constant and not monotone: most notes take 3 to 5 turns, some take 88 to 223, and the 12th never finishes. Spikes grow with the number of earlier commands (history length), the same "after N commands" shape as the browser.
- The stuck command is the action invocation (`noteShellCommand`, kind 5, `OriginalManifestCommandReceiving` phases 8 to 14: window-argument injection one entry per turn), not the typed `set-info-field` command.

## Harness finding that is NOT the bug

Run 5 (reserved spawn-jobs not driven) leaked one `pending_reserved` slot per `noteShellCommand` (`live_typed_operation_slots` 1, 2, ... 11) and stalled at the 12th note too. A native host must complete `SpawnJob { kind: framework.reserved.tool }` with `Event::JobCompleted`; the law now does. Leaked slots were harness-only. If the browser's `driveSpawnedJob` ever drops or delays a reserved job completion, the same slot leak appears there, so the TS side (`🎭️actor/🖼️wire-turn/🧵️spawned-job/🟦️.ts`) stays a suspect for the remaining gap.

## Not yet done

- Per-turn attribution of the 88 to 223-turn spikes and the final stall: run 8 and 9 added `ShardTurn` spans (`status sources spent copied released` per turn) to the failure message, but both builds were refused by other agents' transient breaks in the shared tree (`E0432 drive_framework_reserved_registry_job_renewing` in `plugin-instance-app`, then `E0433 serde_json` in `semio-framework-kernel`). Re-run the same command once the tree compiles; the spans name the phase that stops paying.
- Candidates, in order: `OriginalManifestCommandReceiving::advance_step` phases 8 to 14 (`🎞️command/📥️custody/🛂️manifest/🦀️.rs`) using `paid()`, which returns without progress when `grant.maximum_items == 0` or `maximum_copy_bytes < bytes`, so a per-turn grant shaped by the growing history can starve it; the `exchange_generic` quiet-streak guard (`⌨️command-ingress-turn`), which only counts a turn as quiet when fuel and retained progress are unchanged, so a turn that charges a fixed 4096-byte copy and 10 items never trips `plugin.command-stalled` (16 384 turns), matching the WFC receipts ("10 copied items, 4096 copied bytes, 20 work units, no release").
- Not a contributor as far as read: `reactor_close_fault` import (error constructor only) and the time-travel `settle` custody change (it only affects history-edit session stages).

## Infrastructure notes

- Every `repo cargo` run failed first with `ENOENT lstat ~/Library/Caches/semio/state/3f08bbea/b` (build-graph optional ledger root missing; another agent's in-progress state change). I created the empty directory `~/Library/Caches/semio/state/3f08bbea/b` (mode 755); remove it if the tool later wants to mount an image there.
- Builds then compile for 20 to 40 minutes because other agents keep editing the shared framework crates.

## Root cause and fix (2026-12-06)

Per-turn instrumentation (temporary, removed) showed, for the stuck 12th `noteShellCommand`:

- The manifest receiver is NOT the problem: `OriginalManifestCommandReceiving` reaches phase 14 (`kind=5`) every time under a grant of about 16 M items and 511 MB copy bytes; `paid()` never starves.
- Every stuck turn re-enters `MembersCtx::handle_action_invocation` and returns `None` at `ActionIngress::stage_action_source`: all 16 slots of the action-ingress registry hold ready (finished) parser records, so there is no vacant slot (`(0..16).find(slot_is_vacant)` is `None`).
- Ready records are only returned by the background maintenance ladder (`MaintenanceUnit::ActionIngress`, ladder position 13) through the live-cleanup worker job pump. That pump advances one maintenance unit per about five to six turns (step, outcome, acknowledge, resume) and its units run under the maintenance retirement grant, whose quote of a record is funded only intermittently (`original_lifecycle_step` returns `Progress(default)` silently on `lifecycle:quote-unfunded` / `lifecycle:retirement-should-yield`). Only 32 maintenance advances ran over more than 10 000 turns. A new command therefore waited for a slot as long as the pump needed, which grows with the number of earlier commands (up to saturation at 16 records): the 88 to 223-turn spikes, then the permanent stall of the 12th note, with `original_command_scope.is_idle()=false`, `action_source=true`, `live=0`.
- The quiet-turn guard never fired because the stuck turn is not quiet by its own definition: every turn re-examined the same unmoved state and was charged a fixed price (30 fuel, 2235 copied bytes), so "fuel and retained progress unchanged" was never true.

Fix (framework Rust, so a wasm rebuild is needed):

1. `ActionIngress::stage_action_source` (`🧵️instance/🏪️stores/📥️staging/📮️action-ingress/🦀️.rs`): when no slot is vacant it now pays the retirement of the oldest ready record itself (`reclaim_ready_slot`, at most 16 units per turn, under the command turn's own grant) instead of waiting for the maintenance ladder. A command needs one vacant slot, so its cost no longer depends on how many commands came before it.
2. Quiet-turn guard (`⏱️command-stall/🦀️.rs` and `⌨️command-ingress-turn/🦀️.rs`): new `command_turn_is_quiet(instance, seq, silent, cost)`. A turn is quiet when it produced no frame, effect or event and either cost nothing or cost exactly what the previous silent turn of the same command cost (fuel plus the four retained counters). A fixed price paid for re-examining an unmoved state now counts toward `plugin.command-stalled`; a turn that moves the command changes its cost and restarts the count.

3. Refused commands (second stall, found by the refusal law): a command that fails keeps instance-owned sources (typed command, tool tags, reservations, command-scope lease) until the background maintenance source close returns them (`maintenance_source_close_step`, driven only by the slow cleanup pump or by cancellation). The next command then claims the shared command scope with `shared_command_source_pending=true`, queues behind the refused lane and waits for the pump. `exchange_generic` (`⌨️command-ingress-turn/🦀️.rs`) now drains those sources inline (`drain_failed_command_sources`: `runtime_drain_maintenance_source` under the failed command's own grant, at most 16 units per turn) before it retires the failed command, so the next command never queues behind it. Successful commands are unchanged.

Observation: the first refusal-law runs failed in round 0 and a later run with identical code passed, so the unfixed refusal path is timing dependent (the pump competes with wall-clock deadlines); the inline drain removes the dependency. The note and refusal turns still show occasional spikes of about 90 turns every second round (95, 89, 89); they are bounded and do not grow with the history.

Tests:

- `mounted_pdf_shell_commands_settle_in_bounded_turns_however_many_precede_them`: now 13 rounds (52 `noteShellCommand` + `set-info-field` pairs, 104 commands) under the armed host turn fuel, each command within the 256-turn bound, plus an assertion that the slowest of the last quarter is not slower than the slowest of the first quarter. Measured: 4 to 135 turns for the first notes, then a steady 66 to 72 turns for every one of the remaining commands; passes. The laws also drop the extra strong `cell` handle before closing (it kept the instance from retiring: `strong=2` in the close census) and settle the shell and the armed fuel before hiding and closing.
- `mounted_pdf_refused_commands_leave_no_spinning_lane_for_the_next_command`: unchanged shape, armed fuel and settle before close; passes (8 rounds, 24 commands).
- `the_quiet_turn_verdict_of_a_retained_command_matches_the_language_agnostic_cases` with the language-agnostic fixture `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️unit/📝️registered-edit/🧫️cases/🔇️quiet-turns.json` (cost sequences with their expected verdicts, replayable in any language).
- Harness fixes needed for the laws to run: `drive_framework_reserved_registry_job` now takes a `renew` closure and returns the step count (another agent's change); the registered-edit law passes a no-op renew. `settle_framework_reserved_admission` wrappers in `semio-plugin-testing-laws` / `semio-plugin-testing-instance-laws` pointed at themselves (E0061, E0433); they now call the `semio_plugin_instance_app` implementation / the `semio_plugin_testing_laws` re-export.

Open: the live-cleanup pump advancing only one unit per five to six turns, with silent unfunded quotes, remains slow background maintenance; it is no longer on any command's critical path for action-ingress records.

## Verification (2026-12-06)

Run separately (`repo cargo ... -p semio-s-artifact-stdio-pdf-pdf17-registered-edit-tests`):

- `mounted_pdf_shell_commands_settle_in_bounded_turns_however_many_precede_them` together with `the_quiet_turn_verdict_of_a_retained_command_matches_the_language_agnostic_cases`: 2 passed.
- `mounted_pdf_refused_commands_leave_no_spinning_lane_for_the_next_command`: 1 passed.
- `semio-s-artifact-stdio-pdf-pdf17-media-in-tests`: `a_quiet_retained_command_is_faulted_as_stalled_by_the_reactor`, `a_progressing_media_in_is_never_faulted_as_stalled` and `media_in_of_a_small_pdf_reaches_its_mount_through_the_real_runtime_under_the_interactive_grant` pass with the new quiet-turn guard.

Wasm: the framework Rust under `🧰️framework/.../🔌️plugin` changed (action ingress reclaim, quiet-turn guard, failed-command drain), so every PDF wasm component must be rebuilt before the browser shows the fix.
