# s5d-win report

## Status: code done, gates NOT yet run (builds queued behind the capacity grant)

## Task 1: OriginalWorkScope Drop panic
- Root cause was already fixed in code (`DEV-PUZZLE-5D-FULLY-WORKING-END-TO-END/original-work-scope.md`): `performed(0)` no longer counts as work (`work-action/operation` `self.performed|=delta!=0`), and `with_original_effect_at` (job context) settles the action on every exit path. I re-read both and found them consistent.
- Reproducing laws already exist in `semio-framework-job` test `original-close-context`: `an_explicit_zero_work_receipt_settles_and_leaves_fuel_untouched` and `an_error_inside_the_effect_exchange_cancels_its_action_instead_of_leaving_it_live`. 5D `prepare_child_effect` reports `performed(0)` on idle/pending branches, which is exactly the zero-work case.
- NOT verified: the job test run (log `🗑️generated/s5d-win/job.log`) was queued, no result yet. No new test added.

## Task 2: R10/R11 gates
- Earlier logs: `h5` (host-admission `--lib world3d`) 16 passed; `i5` (interaction `--lib transform`) 9 passed, both before this lane's edits. Rerun script `s5d-win-gates.sh` (unit-2, interaction, host-admission, v1 `apply_sharing`) was started; logs `🗑️generated/s5d-win/{unit2,interaction,host,sharing}.log`. Results pending.
- unit-2 previously 108/112 (4 failures: unknown action key `importSnapshot` / foreign-schema refusal, per s5d-report). Not yet investigated; may already be fixed by other lanes.

## Task 3: R10 code
- `world_selection_json_ex` (5D `🧊️3d/🦀️.rs`): the `world3d_selection_json` + parse round trip is replaced by a typed `json!({method,mode,ids,hoveredId})`; unused import removed.
- `part_kind_field` now reads a `part_kind_rows` index (id -> first catalog row) built once per `suggestion_rows` call instead of three linear scans per row.
- Laws added in `🧊️3d/🧪️tests/🔬️unit/🦀️.rs`: `the_typed_selection_record_equals_the_reference_record_on_the_base_keys` (equal to the framework reference record, same key order) and `the_indexed_part_kind_field_equals_the_reference_scan` (duplicates, empty fields, missing catalog). Uncompiled so far.

## Update (second pass)
- `import5d-report.md` says the 4 unit-2 failures were a test-helper bug, fixed by the import lane (5D unit-2 112/112 there). Not touched here.
- My gates (job, unit2, interaction, host, sharing via `s5d-win-gates.sh`) are STILL queued (job queued 22:30, unit2 22:35; no result at 22:36 by `date`). Real results are pending; the code edits remain uncompiled.

## Job gate result (22:37)
`semio-framework-job --test original-close-context`: 8 passed, 1 failed. Task 1 is verified: `an_explicit_zero_work_receipt_settles_and_leaves_fuel_untouched` and `an_error_inside_the_effect_exchange_cancels_its_action_instead_of_leaving_it_live` pass, so the OriginalWorkScope Drop panic is fixed at the root. The one failure, `effect_close_yields_on_a_narrowed_turn_that_cannot_fit_then_completes_on_a_wider_one`, asserts `demand.copy_bytes > 64` for a 1799-byte `ControlledRetirement` owner. It is a retirement-demand fixture, unrelated to the scope or to this lane's files, and was not touched.
unit2/interaction/host/sharing logs remain pending in `🗑️generated/s5d-win/`.
