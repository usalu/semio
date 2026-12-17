# PNG Import Performance: Per-Turn Overhead Root Cause And Fix

## Observation

The mounted React Raster import takes 14.4 s for a 687-byte PNG and 39.3 s for a 262,913-byte PNG while the inner pixel work is milliseconds. The passive audit shows guest hops (`worker.guest`, `refresh.guest`, `patch.install`) dominate, not `importPngFile` itself. The same pattern appears for Magic Wand (22 s wall, 8.9 ms of inner producer clock), so the cost is in the framework's retained-command job turn structure, not in the codec.

## Root cause (static, from the live source)

`ArtifactRetainedCommandJob::advance_original` does exactly one frontier per original turn. Around every `ArtifactCommandWorkStep::Progress` it additionally spends turns on two publications, and the contract that should bound them does not apply to PNG import:

1. Raster declares `importPngFile` with checkpoint 64 / progress 16. The producer only enables cadence batching (`aligned_checkpoint_steps`) when both are equal, so the unequal pair means a checkpoint is due after every single Progress step, and a (static, empty) preview is published after every step too.
2. A checkpoint is captured by `ArtifactCommandCheckpointCursor::advance_one`, which wrote one byte per turn: 48 header bytes plus the work bytes, each its own original turn, followed by bind, complete, publication bind/stream/init/append/seal/deliver and a separate multi-turn retire (publication close, cursor close).
3. A preview publication costs another bind/stream/init/append/seal/deliver plus retire sequence.

So one cheap work step costs on the order of 80 original turns (1 work, roughly 12 preview, roughly 65 checkpoint), almost all of it fixed bookkeeping that does not depend on image size. Every original turn re-enters the mounted guest, re-checks cancellation/deadline/grants and re-issues UI acknowledgements (the 22 `patch.install` / 18 `refresh.guest` measurements), which is why the 256x256 stored image (more steps, same per-step tax) is 2.7x slower than the tiny one while the PNG bytes themselves cost nothing.

## Fix

Domain-neutral, framework:
- `🧵️retained-command/📸️checkpoint/👣️cursor/🦀️.rs`: `advance_one` now copies the funded run of bytes (at least the one quoted byte, up to the grant's `maximum_copy_bytes`) in one turn. Exact one-byte grants behave as before (the existing companion law still holds); the mounted 1 MiB copy grant captures a whole ARC1 checkpoint in one turn instead of 48+.
- `🧵️retained-command-job/🦀️.rs`: with an aligned cadence the Progress arm now publishes its preview only on the same step that is checkpoint-due, so previews follow the declared `progress_every_steps` instead of every step. Added a feature-gated `test_set_aligned_checkpoint_steps` setter (no production setter).

Raster:
- `🎞️reserved-import/📂️file/🦀️.rs` (two lines) and `🎮️commands/📥️import-png/🧪️tests/fixture.json`: `importPngFile` contract 64/16 becomes 16/16, so the existing aligned cadence applies. The factory refuses checkpoint resume, so this does not weaken any replay guarantee.

## Regression test

`🧰️framework/.../🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-4/⏱️retained-progress-turn-bound/🦀️.rs` (included from part-4 `🦀️.rs`; crate `semio_plugin_tests_05_4`, test `retained_progress_steps_cost_a_bounded_number_of_original_turns`). It drives 32 real Progress steps through the actual `ArtifactRetainedCommandJob`, `OriginalJobFixtureCaller` and paid return origin in three configurations (byte-per-turn copy grant as a proxy for the old cursor, bulk grant with per-step checkpoints, bulk grant with aligned 16), prints `RETAINED_PROGRESS_TURNS`, and asserts: bulk at least halves per-byte turns, aligned spends fewer turns than per-step, exactly 2 checkpoints and 2 previews over 32 aligned steps, and at most 20 turns per small step.

## Status and measurements

The host was memory-saturated: both `repo test-rust` (twice, exit 130 after the capacity wait limit) and the backgrounded `repo cargo ... test` stayed queued behind other agents' jobs ("waiting for capacity ledger", over 1,400 s) and no native timing or test verdict exists yet. No number above is measured; the 80-turn figure is an estimate from the source. The background run writes `🗑️generated/png-import-perf-turns-2.log`; look for the `RETAINED_PROGRESS_TURNS` line and tighten the 20-turn bound to the measured value.

Coordination notes: the aligned16 worker fixture draft (`aligned-worker.fixture.json`) expects 32 previews; with preview cadence honoring the alignment it must expect 2.
