# Ordinary typed command start serialization (2026-11-30)

Law: `unit_tests::window_laws::eight_concurrently_admitted_nudges_all_settle_and_move_eight_steps`.

## Architecture (verified)
- `latest_wins_order` is the FIFO of ALL pending typed commands (ordinary and latest-wins); `advance_latest_wins_command_one` starts the front one via `start_typed_command_operation` (captures roots). Gesture streams are not in this queue.
- Ordinary = `registration.latest_wins_target(command)` is `None`; such a pending starts with `accepted = true`.
- All eight ordinary pendings started and captured the same root before the first published; `typed_operation_document_is_fresh` then staled seven.
- Latent bug: a pending ordinary command whose document revision moved took the latest-wins restart branch, set `accepted=false`, and would fault on a missing latest-wins target.

## Design
1. `MountedTypedCommandFullOperation.ordinary_serial` marks a started ordinary command (set in `start_typed_command_operation`).
2. `PendingLatestWinsCommand::ordinary()` classifies the pending command.
3. `ToolOperations::ordinary_typed_operation_unsettled()`: any live op with `ordinary_serial` in stage `Worker` or `Publishing`.
4. Gate in `advance_latest_wins_command_one` before the context/start steps: an ordinary pending that is ready stays queued (no fault, backpressure) while an ordinary op is unsettled. It starts after the previous one left `Publishing` (document published), capturing the fresh root.
5. Restart (rebase of lease and frontier on a moved revision) keeps `accepted = ordinary()` so queued ordinary commands rebase their lease and frontier and stay admitted instead of entering the latest-wins key lookup.
- Latest-wins commands never set `ordinary_serial`, so live drags/gestures never block ordinary commands; ordinary ops in `AwaitingAck`/`Retiring` do not block.
- Trade-off: the FIFO is head-of-line, so a latest-wins command queued behind a gated ordinary command waits until that ordinary publishes (bounded by one ordinary operation).

## Files
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs` (field)
- `.../🎮️command/📥️admission/🦀️.rs` (`ordinary()`)
- `.../🧵️instance/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs` (`ordinary_typed_operation_unsettled`, restart keeps accepted)
- `.../🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs` (set flag at start)
- `.../🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs` (gate)
- `ordinary_serial: false` added to every other struct literal (frontier, emission, tests: owned-child driver, cancellation keys, publication boundaries, slot fairness, publication-retirement-authority).

## Results (3 runs used)
1. Run 1: refused before compiling, `semio-plugin-instance-jobs` exceeded its 262144 byte source boundary by 300 bytes. Fix: the `ordinary_typed_operation_unsettled` helper moved from the jobs crate into the publication gate file.
2. Run 2: compiled; the stale fault is gone (all 8 nudges settled, witnesses `[64, 128..135]`). The law then failed on its own assertion: `completion_operations` also carries the earlier selection op 64 (9 distinct, expected 8).
3. Law fix: it now records the 8 admitted operation ids and asserts they are a subset of the witnessed set. Run 3 was SIGKILLed by host memory pressure (swapping) during the framework build, so this edit and the final law are UNVERIFIED.
- `semio-plugin-tests-09-2` regression NOT run (run budget exhausted).
