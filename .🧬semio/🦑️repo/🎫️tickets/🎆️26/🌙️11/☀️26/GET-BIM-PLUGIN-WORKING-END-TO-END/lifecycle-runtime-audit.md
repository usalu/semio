# BIM Lifecycle Runtime Audit

## Current evidence

The latest completed reported gestures run (run 14) still failed `a_wall_is_typed_through_the_entry_field_of_the_mounted_window_and_escape_empties_the_field` with an engagementInput publication stall; nine additional store-slot failures appeared in that run. Run 8 passed 181 and failed the typed-entry test. The 11/30 targeted rerun never executed its test binary and was cancelled under memory pressure after 651 units; its source snapshot also reported 112 used files changed during the run. Neither it nor a component compile proves a lifecycle fix. The last report says the history receiving fix was not rerun and does not establish a passing setView test.

Current editor and viewer owner producers still call `persisted_document_store_owners`, consistent with the history-wire fix. `MutationApplyEdit` still uses `EDIT_TURN_WORK = 4096` and contains early idle paths before its later no-progress fault. The known inner Edit stage, actual work quote, and work availability were not observed; current code inspection cannot prove whether any peer change fixed the typed-operation stall. Previous symptoms can have moved to another phase. The no-progress invariant alone does not establish a runtime pass.

## Narrow regression targets

Use the existing model workspace via `repo cargo --store=shared --configuration=prototype -- test --manifest-path ✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml -p <package> <filter> -- --nocapture`. Select `semio-s-artifact-bim-model-gestures-tests` and filter `a_wall_is_typed_through_the_entry_field_of_the_mounted_window_and_escape_empties_the_field` for engagementInput. Select `semio-s-artifact-bim-model-v1` and filter `two_plan_windows_keep_their_own_storey_and_camera_and_the_document_stays_untouched` for setView. The same v1 test binary mounts the editor completeness tests; filter `history_edits_end_to_end` to select both ordinary and conflict history tests (check listed test names before relying on substring). These are targeted test executions, but still compile and link a large dependency closure.

The generic `mutation-apply` suite identified in `lifecycle-edit-static-analysis.md` is smaller and has exact-grant receiving fixtures; it can test a newly identified lower-level regression once the failing stage is known, but current generic coverage does not reproduce or disprove the BIM-specific stall.

## Cache and limits

The cancelled 11/30 run reported 95 local unit hits, nine fleet fetches, 455 locally compiled, and 92 offloaded, so matching units may be reused by the repository runner. A bounded scan of accessible Cargo lane/store locations found no named v1 or gestures test binary; this is not an exhaustive cache or receipt validity proof. No matching current-tree passing test receipt was found in the cited reports. Treat caches as potential compile savings, not a test result; use normal repo cache validation against the current tree. No build was started for this audit.
