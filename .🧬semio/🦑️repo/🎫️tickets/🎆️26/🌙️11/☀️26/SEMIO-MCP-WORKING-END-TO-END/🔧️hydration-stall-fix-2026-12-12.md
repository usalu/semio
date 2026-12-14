# 🔧️ Hydration stall fix - 2026-12-12

Base paths below are under `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`.

## Changed files
- `🗃️document/🗄️document-archive-load/🦀️.rs`: `ActiveDocumentArchiveLoad.hydration_work: u64` and `note_hydration_work()` (restores the missing symbol called at `🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs:366`). `document_archive_load_completed` takes `hydration_work` (new 5th arg); `status_with_decoded` adds it to `completed` and to `total`. Unit laws updated plus new law `hydration_work_advances_completed_while_the_fold_counter_is_frozen`. No json fixture used this function.
- `🧵️instance/🏁️close-maintenance/🪜️maintenance-ladder/🦀️.rs`: `expire_archive_stall` drops the axis (the "starved on items" wording) when `document_archive_maintenance_is_runnable(grant)` is true.
- `🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🔣️.json`: new hold `a-crawling-fold-advancing-completed-each-poll-never-expires` (completed +1 per poll across 80 s) and new scenario `a-frozen-fold-completed-expires-by-time-after-its-last-step` (completed frozen at 3 expires at 30 s). Both run through the existing Rust test `every_stall_scenario_ends_as_a_typed_fault_with_its_axis_within_the_ceiling`.

## Not done
- Fold batching (item 2) skipped: the note describes changes across `🔁️fold` (summed markers, chained step actions, `batch.json`), `step_original`/`original_step_demand` signatures and hydration `fold_step_quote`/`with_native_receiving_exact`/`last_wait`; the current files were rewritten, so this is a broad re-implementation, not a local re-apply. With the progress witness fixed, a crawling fold no longer faults, but still takes ~312 turns for an empty note.

## Verification
- Not compiled: `repo cargo` refused ("installed repo does not match the checkout's contract or schema version", reinstall running in background, log `/Users/ueli/.local/share/semio/repo/reinstall.log`; fix `repo run repo-mcp:install`). No workaround with raw cargo. Retry: `repo cargo --store=shared --configuration=prototype -- check -p semio-os-mcp-plugin-instance`, then tests for `progress_laws` and `archive_stall_policy_laws`.
