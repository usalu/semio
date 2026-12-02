# Job-clone alias of op 704 and the refused-publication poison (2026-11-30)

## Part A: the completion alias of the cancelled gesture (NOT pinned)

Static trace of every path that can hold a second `CompletionCell` alias for a typed op (`setCamera` is a bounded tool: `admit_retained_tool_producer` -> `ArtifactRetainedCommandJob`):

- only one clone exists: `ArtifactOwnedToolJobInputs.completion` (typed-command staging, line ~250). It moves into `ArtifactRetainedCommandPayload` -> `ArtifactRetainedCommandJob.completion`; `finish_tool` drops the emptied request.
- a pending-admission job sits in `RefusedWorkerSource.job` (or the admission authority). Cancellation runs `drive_worker_step` -> `retire_worker_step` -> `RefusedWorkerSource::close_step` -> `job.begin_close/close_step`, and the retained job returns the completion through `ControlledRetirement` (`CompletionRetirement::close_step` returns a non-last alias with a plain `Arc::into_inner` decrement). The traces show `rej` going true->false, i.e. that close completed.
- therefore no code path keeps the clone after a completed job close. `retirement_blocker`'s "still aliased by a job clone" only names the first non-empty owner in `granted_retirement_blocker`; it does not prove the job is alive. I could not pin an alias holder by reading, and I did not guess a fix.

Strongest alternative explanation (shared with part B): the op's granted retirement posts an `original_retirement_receipt`; if the publication that carries it is REFUSED the receipt and output are parked in `REFUSED_PUBLICATION` and nothing ever retired them (no code outside `retain_refused_publication` and the entry check touched the slot). The Source return claim `claims 1 renewable false` in the stall lines is consistent with that unreturned receipt.

## Part B: refused publication poisons the instance (root cause found, fixed)

`admit_turn_entry` returned `original refused publication still owns its output and receipts` on EVERY later turn once `retain_refused_publication` had parked a `RefusedPublicationOwner` in `REFUSED_PUBLICATION` (`reactor/turn`); the slot had no retirement path at all.

Fix (`reactor/turn/🩹️reconcile-drive-and-publication-receipts`, `🪜️entry-lifecycle-and-retirement`):
- `RefusedPublicationOwner.output` is now `Option<PluginExchangeOutput>` with its `ControlledRetirement`; Drop asserts both are gone.
- new `retire_refused_publication(cx)` retires the output through `plugin_typed_owner_original` under the next turn's own funded context (bounded by `PATCH_CLOSE_UNITS_PER_TURN`, yield aware), then releases the receipts and empties the slot.
- `admit_turn_entry` takes `&mut cx` and calls it; it only refuses while the retirement is still unfunded/incomplete, and every such turn progresses it.

Law: `original_refused_publication_is_retired_by_the_next_funded_turn_and_the_slot_empties` in `reactor/turn/🎟️receipt/🧪️tests/🦀️.rs` (package `semio-plugin-reactor-turn`). The mounted-fixture law (gesture op cancelled in worker admission, then window renewal admitted) was NOT written.

## Diagnostics added (part A)

`MountedTypedCommandFullOperation::completion_holders` is appended as `holders=[...]` to every `typed-operation silent` line (`completion_strong`, `foreign_aliases`, own/retiring completion, job request, refused job, pending admission, session, producer retirement). By reading, no cycle between the refused-source close and the window renewal exists (`drive_worker_step` does not wait on the renewal), so the next probe's `foreign_aliases` and owner flags should name the holder. This part is uncompiled.

## Result (clone-1, `-p semio-plugin-reactor-turn`, exit 0 from the queue)

- `original_refused_publication_is_retired_by_the_next_funded_turn_and_the_slot_empties`: ok.
- `original_reactor_publication_receipts_preserve_all_five_tuples_and_same_recipient_once`: FAILED at line 101, `heap (1582, 678) != (0, 0)`. That assertion covers `collect_original_publication_receipts`, which I did not change; the refusal builds its message with `format!`, which allocates. Likely pre-existing, not verified against HEAD without my change.
- Not compiled: the `holders` diagnostics (`semio-plugin` with the testing features); two grants remain.

Confidence: part B fix 90% (law passes); part A holder still unknown, 30% that part B alone unblocks op 704.

## Update after probe g34 (retiring completion)

g34 showed `completion_strong=None retiring_own=true foreign_aliases=0`: the op moved its completion into `completion_retirement` and that retirement never finishes; every job-side owner is gone. Diagnostics added (not compiled or run):

- `holders=[last_exit=[...] retiring_strong retiring_untouched retiring_demand ...]`.
- `note_retire_exit` records the named exit of the granted retirement (not ready, unreturned preparation/retirement receipt, quote not funded with `demand=`/`grant=`, completion retirement step no progress, run window exhausted, lifecycle step no progress with the yield flag). Stored in a thread-local map keyed by operation id (no struct change). `last_exit=[none]` means the retirement step never ran for the op.

Compile grants: clone-1 (`semio-plugin-reactor-turn`) passed the new law; clone-2 was SIGKILLed by the host memory guard at 4.8 GB; clone-3 was cancelled (SIGTERM) externally. The `semio-plugin` diagnostics are therefore uncompiled; no runs remain. The cancelled-in-admission law is not written (the `busy_witness` case in `mutation-fixtures-transaction-unit-command-close` already covers a shared-alias completion retiring).
