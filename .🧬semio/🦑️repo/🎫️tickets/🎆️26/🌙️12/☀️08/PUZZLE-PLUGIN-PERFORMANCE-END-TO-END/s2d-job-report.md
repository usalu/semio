# s2d-job report (items 8 and 9)

## Item 8: checkpoint contract
- `JobTurn` is a puzzle-plugin type (`✏️s/🔌️plugins/🧩️puzzle/🎮️commands/📤️jobs/🦀️.rs`), not a framework crate. The framework job crate was not touched.
- New contract: `JobTurn::Checkpoint { applied_progress, delta: CheckpointDelta }` with `CheckpointDelta { head, keep, append }`. New state = `head` over the leading bytes, bytes up to `keep` retained, `append` at the end. `CheckpointDelta::full(bytes)` is the replace-all form, `apply` and `into_state` rebuild.
- `JobOutbox` owns the previous checkpoint state (`state`). A checkpoint turn applies the delta in place and lends it as the publication source, then takes it back when the publication retires. `state` capacity is released at close (`source_release_demand`, `terminal_is_empty` and the final close step include it).
- 2D fill run (`Puzzle2dFillRunJob::checkpoint_delta`): hands over the 44-byte header plus the placements appended since the last checkpoint. Cost per checkpoint is `HEADER_BYTES + 12 * new placements`; the job no longer copies its whole placement buffer.
- Every other implementer updated (no legacy variant): 3D fill-run, 3D interactive-fill (empty), 5D precompute, 5D import support, 2D session import. These use `CheckpointDelta::full`.
- Limit: the retained publication still copies the full lent state into payload pages (framework `advance_from_source`), so the host-visible checkpoint payload remains O(P). Removing that needs a delta publication kind in the framework job payload (out of lane).

## Item 9: 2D handle count and decode
- `Puzzle2dPlaySnapshot::handle_count()`: counted once per immutable root from the typed authority (no Value materialization), shared by clones, forgotten by `forget_derived`. The three per-command recounts (`puzzle2d_handle_count`, now removed) use it.
- `publish_handle_one` reads the typed handle from `snapshot.typed()` instead of `to_value` plus `from_value` per changed handle.

## Laws
- `fill_run_checkpoint_deltas_cost_only_the_new_placements_and_rebuild_the_full_encode` (new): 48 checkpoints, cost bound per delta, rebuilt state equals `FillRunCheckpoint::encode` and decodes to the pushed placements, plus `full` replace and head/keep/append cases.
- `append_only_checkpoint_bytes_equal_the_full_encode_at_every_prefix` (kept).
- `cached_handle_count_and_typed_handles_equal_the_value_view_references` (new): count equals the Value recount for both shipped examples, clones agree, forget recounts; every typed handle equals the Value-decoded one.

## Gates
- `semio-s-artifact-puzzle-2d-v1 --lib`: 9 passed.
- `semio-s-artifact-puzzle-2d-unit-tests --lib`: 120 passed, 1 failed (`original_node_emission_publishes_and_undoes_with_exact_receipts`, the known failure).
- `semio-s-artifact-puzzle-2d-history-edit-runtime-tests --lib fill_run`: 10 passed, 1 failed. The new delta law passes, as do the fixture, collision, resume, and interactive-ceiling fill laws. `fill_run_start_complete_finalize_is_one_undo_entry` fails at the undo step with a fixture grant mismatch ("registered fixture tool run receipt differs from its original caller authority"). It is the same family as the known `original_node_emission` fixture-receipt failure and does not touch checkpoint payloads. I could not baseline it on a clean tree (shared worktree, no reverts), so treat it as unverified.
- 3D `semio-s-artifact-puzzle-3d-precompute-fill --lib` compiles (the 3D fill-run line already uses `semio_s_plugin_puzzle_jobs::CheckpointDelta::full`; another writer touched it). 3D fill-run laws were not run.
- 5D: `--locked` refuses because `5d/Cargo.lock` is stale, so the 5D edits (three one-line `CheckpointDelta::full` wraps) are unbuilt. Not edited by me; the lock owner must refresh it.

## Notes
- The 2D `Cargo.lock` was briefly stale for `--locked`; another lane fixed it. I did not edit it. `push_placement` on the 2D run job is now `pub` (the mirrored test crate needs it).
