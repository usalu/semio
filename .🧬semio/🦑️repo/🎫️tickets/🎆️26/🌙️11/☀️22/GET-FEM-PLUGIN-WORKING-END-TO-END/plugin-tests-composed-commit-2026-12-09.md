# 🧪️ plugin-tests: composed-commit laws (tests-16) and tests-06 / tests-09-2, 2026-12-09

## Verdict on the three suspects

None of them is the cause. Bisect: with `StepContext::refuse_impossible_receiving_need` removed from `with_native_receiving_adaptive_work` and `ClockStride::nested` reduced to `recalibrating()`, the failing set of `semio-plugin-tests-16 checkpoint` was identical (same four tests, same panics; the repin still needs 378 units). `history.nothing-to-commit` is not on the path either: the composed parent's children are checkpointed first, so the route runs with `defer_receipt` and answers `Pins`, never the refusal. Sources were restored byte for byte afterwards (`note_blocked` is only read by the numerical drivers).

The tests drifted behind the production machinery they drive (original receiving custody, incremental repin, sealed -> retired -> published commit), see below. The whole `semio-plugin-tests-16` lib is red for many other reasons too (25 of 42 failed in a full run, e.g. `child member does not match its exact admitted identity and ownership`, `producer stalled for 256 turns`); that is a different, broader peer area and not touched here.

## Causes and fixes (tests-16, filter `checkpoint`)

1. `a_composed_checkpoint_commit_is_driven_one_ready_unit_per_turn_with_progress`
   - The continuation units were polled through a bare `OriginalJobFixtureCaller::turn`. A composed commit with pins ends in the `Repin` stage, and `OriginalRepinPublication::capture` requires the receiving ledger of an attached, receipted decoder (`Repin requires its original receiving ledger and recipient`). The production actor turn always supplies one; the bare fixture turn never did.
   - The law "exactly three units" is obsolete: after the two child units and the route unit the commit repins its pins in one incremental unit per phase (about 380 units for one child), then seals, retires its owners and only then publishes.
   - Fix (test): the units are driven as host turns of a persistent `OriginalFixtureCaller::host_turn` (decoder, dispatch, epoch, local row acknowledgement, fresh turn fuel, the documented pattern for laws that drive the reactor over many polls). Assertions now state the real law: first two progress reports `(1,3),(2,3)`, more than three units, `applied < total` while running, progress only advances.
2. Production defect found on the way: progress overshoot. `step_framework_reserved_commit` counted `applied` per unit but `total` stayed at `children + 1`, so a repinning commit reported `applied > total` (a progress bar over 100 percent for hundreds of units). Fix (production): after each non-final unit `total = max(total, applied + 1)`, so a running commit never reports itself complete and stages that discover more units (repin) grow `total`.
3. `a_composed_checkpoint_commit_cancels_between_units`: a cancelled commit now seals with its fault, retires its lease and owners, and only then hands the outcome over (the law `checkpoint_completion_waits_for_retirement_and_outbox_capacity`). The test expected the outcome right after the sealing unit. Fix (test): pump units (bounded at 256) until the outcome appears, then assert `interactive-job.cancelled` as before. Also on the host-turn caller.
4. `checkpoint_completion_waits_for_retirement_and_outbox_capacity`: the loop bound of 128 units is below the real repin length (378 units to seal with one child). Fix (test): bound 1024, the same guard size as the retirement loop in the same law. No production change.
5. `shared_retained_command_checkpoint_resumes_exact_cursor_and_cancels_with_bounded_close` (the tool-job admission one): `OriginalJobDecodeOwner::empty()` has no Source loan, work issuer or return table, so `admit_original_tool_construction_settled` could not settle in its first turn (`assert!(..unwrap())` false). Fix (test): `caller.birth_returns(stock)` and `caller.receipted_decoder(stock)`, the same setup as `OriginalFixtureCaller::admit`. That moves the failure forward only; the test is still red, see Open.

## tests-06 / tests-09-2

- Cause: `tests-06/🦀️.rs` mounts `🧪️tests/🔬️tool-run` which calls `semio_framework_async::poll::resolve_ready`, but `semio-plugin-tests-06` did not declare `semio-framework-async`. No generator exists for these manifests (no script or schema in the repo emits the `🧷️companions/*/Cargo.toml` files; they are checked-in manifests next to their `project.json`), so the source of truth is the Cargo.toml itself.
- Fix: `semio-framework-async = { path = ... }` added to `[dependencies]` of tests-06 (without `entrypoint`, `poll` does not need it).
- Second break while building 09-2: `extern crate semio_plugin_testing_laws as app_testing;` was unconditional but the crate is a dev-dependency of 09-2 (`[dependencies]` empty), so the non-test lib build failed (E0463). Fix: `#[cfg(test)]`, like the sibling externs.
- Also: a peer's half edit broke the `semio-os-store-engine` build (`crate::lifted_document_materialize::uncommitted_edit_ids` does not exist in that crate); resolved to `semio_os_store_engine_core::lifted_document_materialize::uncommitted_edit_ids` (the crate that owns it, and the path the sibling modules use).

## Results (native, `-j 3`, `C:\t\pt`)

- `semio-plugin-tests-06`: 5 passed, 0 failed.
- `semio-plugin-tests-09-2`: builds; 78 passed, 3 failed, none related to the dependency: `a_composed_document_crosses_a_media_edge_with_its_children` (`the archive load settles within its authored turn bound`, `member-owners-media-edge-and-clipboard` line 51), `copy_emits_clipboard_write_effect_with_no_operations` (left 0, right 1, line 186), `peer_roster_saturation_cancel_stale_and_interrupted_close_preserve_exact_authority` (an owner of `peer_roster_publications` not terminal-empty after the interrupted close). Same family as the rest of tests-16: laws whose fixtures predate the receiving-custody and retirement-order changes. Not diagnosed further.
- `semio-plugin-tests-16 checkpoint`: see the final line below.

## Open

- `shared_retained_command_checkpoint_resumes_exact_cursor_and_cancels_with_bounded_close` still fails (`work checkpoint after one custom cursor step`). After the decoder fix the job never leaves `Preparing`: `OriginalJobReturnReceiver::prepare` passes every flag gate (frame present, claim credit unused, no yield, fuel and deadline fine) and returns false at `cx.admit_original_return_origin()` (`parent.admit_return_origin`) in every one of 63 turns, so the job body is never entered (stage stays `initial`). Not the suspects (bisected again for this test). The raw `OriginalJobFixtureCaller` of this law lacks what the host supplies per turn; `turn_with_decoder` plus `acknowledge_return_rows_locally`, `bind_source_epoch(1)` and `retain_dispatch`, and `refreshed_turn_with_decoder` did not make the origin current. Next step: move the law onto `OriginalFixtureCaller::host_turn` as in item 1 (its helpers in `job_close_fixture` take the raw caller and would need the same treatment).
- The wider tests-16 red (25 of 42) and the three 09-2 failures need their own tickets.

## Files

- Production: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs` (progress total), `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/🚦️cursor-admission-dispatch-and-apply-batch/🦀️.rs` (path of `uncommitted_edit_ids`).
- Manifests and externs: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍉️tests-06/📦️packages/🦀️rust/Cargo.toml`, `.../🪛️tests-09-2/🦀️.rs`.
- Tests: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/🧷️composed-checkpoint-commit/🦀️.rs`, `.../📍️retained-operation-close-and-checkpoint/🦀️.rs`.

- Final `semio-plugin-tests-16 checkpoint` (after all edits and the source restores): 4 passed, 1 failed (the open one).
