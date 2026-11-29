# Guest panic `shared original alias must retire or transfer` at `res.space-toggle` (2D and 3D)

Status: fixed, laws green native (private `C:\t\gp`, `-j 3`, deleted). Rust ships with the coordinator's next publish.

## Evidence
`rerun-2127`: BOTH `3d-res__` and `2d-res__` panic at `res.space-toggle` (2D: 3 fatals, 3D: 1, then every tree refresh `plugin.guest-panic`; 3D `error-caption`/`stability` fail on the poisoned guest). 2D `loop`/`waveform`/`phase` failures are NOT panics (console fatal 0): they are the older config-landing defect, owned by the rv agent.

## Root cause
Panic site: `Drop for SharedOriginalStorage` (`value/♻️retirement/📦️allocation-return/🔗️shared/📦️original/🦀️.rs:152`), a bare alias dropped with a live source.
Dropper: `start_typed_command_operation` (`🔌️plugin/🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs`). The stepped typed mount (added with `PendingLatestWinsCommand::children`, 19:44) captures the shared child frontier in the pending cursor, then in its final turn did `pending.children.take()` (plus command, admission, cancellation lease) into plain locals and ran about ten fallible steps (`capture_typed_command_roots`, frontier-moved check, identity encode, snapshot read, window-config duplicate, owned context ...) before the install. Any `?` in that stretch dropped the bare `SharedOriginalStorage` local: panic. Space addresses the focused results window (`windowId` tag); a roster/capture refusal (here "targeted window transient capture requires an attached window instance") is a normal interaction outcome.
None of the five suspects was the cause: not the sparse animation patch, not the lease `Drop` guard, not the ledger handoff, not a supersede payload; the lease guard and ledger quotes only changed how often the refusal path was reached.

Second defect found by the law right behind the first: the pending cursor's own close of its captured child frontier called `ErasedSnapshotRetirement::close_step`, which for the shared factory retirement is hard-wired to `UnsupportedOwner "captured shared retirement requires its borrowed producer"`. A mount faulted, cancelled or superseded before install could therefore never retire its frontier (closing the app failed).

## Fix (by construction, no `mem::forget`)
1. `typed-command/🦀️.rs`: until the last fallible step passed, command, admission, lease and children are only BORROWED from the pending cursor (`as_ref()`); the four `take()`s and the `raw_wire` move sit directly before the infallible producer-request construction. Every error exit leaves all owners in `pending`, whose cursor retires them.
2. `🎮️command/📥️admission/🦀️.rs` `PendingLatestWinsCommand::close_step`: the captured child frontier closes through `close_into` under the same `replied` reply the admission already uses (instead of `close_step`).

## Laws (red before, green after)
- 3D `a_refused_playback_gesture_returns_its_captured_frontier_and_never_panics_3d` and 2D `..._2d` (set-result-animation unit tests): a playback gesture tagged with a window the roster lacks is refused with a typed fault and the app closes terminal-empty. RED on the old code: `panicked at ...shared/original/rs:152:62: shared original alias must retire or transfer` (log `law-3d-red2`); after fix 1 only the close fault above remained; GREEN after fix 2 (3D 7 of 7 `set_result_animation` laws, 2D 9 of 9).
- `a_typed_mount_takes_its_original_owners_only_after_every_fallible_step` (`semio-plugin-tests-01` lib, `🧪️tests/🔬️app-typed-command-full-operation/👪️child-genesis-wire-and-group-owner`): source-order law, each owner is taken exactly once and no `?` follows the first take. 1 of 1 green.
Loop, waveform, phase and toggle in a mounted results window stay covered by `set_result_animation_without_arguments_toggles_play_pause`, `..._applies_one_named_field` and `a_loop_or_waveform_pick_is_remembered_for_the_panel_{2d,3d}` (all green in the same runs).

## Task 4: typed fault instead of a panic in production?
Checked, answer no for the Drop itself, yes for the exits. `Drop` cannot return a value, and the framework's drop assertion (the same on `SharedOriginal`, births, retirement cursors, about 100 types) is its leak detector. The host already classifies the trap as the typed `plugin.guest-panic` fault (law `guest-fault-trap` and the `guest-fault` schema vector), but a wasm guest cannot unwind, so the guest is poisoned afterwards; softening the Drop into a recorded fault would turn every future leak into a silent one and needs a design owner. What this change guarantees instead: the only site that held a taken shared original across fallible steps (grep of every `children.take()`/`captured_child_content.take()`/`SharedOriginalStorage` holder in the plugin family found no other) now cannot reach it, and the source-order law pins that. Open for a design decision: a framework-wide "unretired original" fault channel.

## Files
Product: `🔌️plugin/🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs`, `🔌️plugin/🎮️command/📥️admission/🦀️.rs`.
Tests: 3D and 2D `🎮️commands/⏯️set-result-animation/🧪️tests/🔬️unit/🦀️.rs`, plugin `🧪️tests/🔬️app-typed-command-full-operation/👪️child-genesis-wire-and-group-owner/🦀️.rs`. Runner: `guest-panic-law-run.sh`.

## Notes
Native runs were interrupted repeatedly by peers' transient compile breaks (`with_native_receiving_exact`, `EigenOutcome`/`EigenCaptionTerms`, `debug_l3d6_ladder_step`, stdio contract, `RowAction.pressed`); retried until green. To re-verify in the browser after the publish: `node matrix-v3/run.mjs 3d --only res.space-toggle` and the 2D twin (Space must toggle with the focused Results window; hovering alone is a refusal, now a typed one).
