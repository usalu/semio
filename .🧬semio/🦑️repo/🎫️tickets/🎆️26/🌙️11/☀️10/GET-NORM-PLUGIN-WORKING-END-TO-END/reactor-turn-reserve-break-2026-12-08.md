# Reactor turn reserve break (2026-12-08)

## Finding
- `StepContext::reserve_turn_floor(TurnFloor) -> TurnReserve` and `StepContext::release_turn_reserve(TurnReserve) -> usize` exist in `🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs` (lines ~584 and ~591), together with `TurnFloor`, `TurnReserve`, `retained_items_held_back` and `release_bytes_held_back`.
- They were mid-edit (file modified 10:07) when the E0599 was reported. By the time I looked they were present again, matching the doc comment, the callers (`poll-kernel-turn/🦀️.rs` lines 28 and 95, floor from `plugin_typed_operation_turn_reserve`) and the tests (`🧪️tests/🛟️turn-reserve/🦀️.rs`). No rename or replacement API exists. The removal was transient and I made no source edits.

## Verification
- `repo cargo --store=shared --configuration=prototype -- check --tests -p semio-plugin-reactor-turn`, run from the repo root (the crate's workspace is the root, not `🧰️framework`): Finished, rc=0, no errors.
- Job-context turn-reserve test (`-p semio-framework-job-context --test original-turn-reserve`, run from `🧰️framework`): see the status line at the end.
- Two earlier attempts failed for unrelated reasons: an Nx plugin mismatch in the `ui-styling-tokens:generate` prerequisite (265 unpromoted live-tree changes, sealed snapshot stale), and running from the wrong workspace.

## Test status
Not run to completion. The test command is queued in the repo capacity ledger behind other agents' commands (waiting over 40 min for 3072 MB), so no result yet. Its output goes to `🗑️generated/reactor-turn/test2.txt`, which I left in place because the job is still live. Rerun: from `🧰️framework`, `repo capacity run --memory=3072 --cpu=4 -- repo cargo --store=shared --configuration=prototype -- test -p semio-framework-job-context --test original-turn-reserve`.

Update: the queued test exited rc=75. The capacity ledger refused it because the cache volume `.cache/b/r/m` had only 4.7 GiB free (critical below 8.0 GiB). This is not a test failure. Free space with `repo cache gc` and rerun with `--queued-since=1796731607461` to keep the queue position.
