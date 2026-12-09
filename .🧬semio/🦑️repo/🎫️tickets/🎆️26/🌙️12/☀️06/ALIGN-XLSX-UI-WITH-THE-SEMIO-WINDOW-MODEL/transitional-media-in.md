# Transitional MediaIn failures (2026-12-07)

Crate `semio-s-artifact-stdio-xlsx-transitional`, `--lib`, tests in `✏️editor/🧪️tests/🔬️media-in/🦀️.rs` (module `quick`).

## Results (exact)

| Run | Result |
| --- | --- |
| Transitional `media_in natural_media_save` (3 runs, deterministic, also with the tree restored) | 4 passed, 2 failed, 37 filtered out |
| Base lib | 24 passed, 0 failed |
| Strict lib | 29 passed, 0 failed |
| Umbrella `--test edit_rules_laws` | 13 passed, 0 failed (the grid option law fix holds) |

Failing, both deterministic:
- `media_in_of_the_small_budget_workbook_completes_under_the_interactive_grant`: `MediaIn did not complete within 512 turns`. Census: 466 turns `CommandPending / MoreWork [typed_operation, command_ingress]`, 46 `[command_ingress]` only, `items` copied per turn 68 to 70.
- `natural_media_save_reopens_the_same_workbook`: `MediaOut` returns the genesis workbook (`Sheet1`, no cells, no shared strings) instead of the imported `Data`/`Notes` workbook.

The four other media-in tests pass (shard budget small and marketplaces, resident editor, two millisecond wall).

## What the failure is (measured, `SEMIO_RUNTIME_DIAGNOSTICS=1`)

Every stuck turn prints `typed-operation continuation units=2 items_at_entry=10 items_left=10`, then `turn phase continuation: delta 0`, with `[TRACE] reactor more-work ... sources=["typed_operation","command_ingress"]` and no gate named. The mounted interactive policy (`MountedOwnerPolicyV1::INTERACTIVE_COMPONENT`, `mounted_policy()`) grants 64 retained items per turn. The ingress phase (the still pending `MediaIn` page, run before the typed-operation continuation in `poll_kernel_turn`) spends about 54 of them, so the publication pump is entered with exactly 10 items. One receiving step needs strictly more than the scope headroom of 10 (`publication_turn_funds_step`), so the pump ends the turn unfunded and uncounted, forever. No xlsx declaration is read in that loop.

This is the same starvation already documented for this very test on 2026-11-29 (`COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR/claude-xlsx-mediain-stall.md`: ingress spends 50 to 72 of 64 items, `drive_typed_operation_worker` entered with `items=0`). It was then masked by making the stall verdict count only untouched turns; the ordering (ingress before continuation, no reserve for the pump) was left. Whether the pump gets more than 10 items depends on the exact per-turn ingress cost, so the test sits on a knife edge: on 2026-11-29 it passed in about 151 pending turns, today the cost is stable at the 10-item floor.

The same signature (`phase_items <= 10`, "cannot fund one receiving step") is being chased by another agent on an unrelated app (raster, `RASTER-PLUGIN-END-TO-END/raster-mounted-switch-stall-2026-12-07.md`), and the shared pump file `🧰️framework/.../🏃️mounted-run-and-pump/🦀️.rs` carries uncommitted work-in-progress (indivisible-quote hand-back `publication_turn_funds_quote`, `[stallprobe]` eprintln probes) plus trace-only edits in `command-ingress-turn` and `more-work-sources-and-tracing`. That quote hand-back concerns tool settlement stages (Scrub/Typing) and does not change this stall (rerun after it landed: same census).

## Is it today's XLSX UI change?

No evidence for it, one measured exclusion, one not excluded:
- Excluded by experiment: the new Source window kind and its layout tab. Temporarily removing `snapshot_source_window_definition()` and the Source tab from the Transitional editor (everything else as today) left both tests failing exactly as before (4 passed, 2 failed). Restored afterwards; the diff against HEAD for the Transitional editor is back to today's intended state.
- Not excluded, but not plausible: mode tools, cell commands (`edit::install`), navigator lifecycle controls, layout slice. Removing the install made assembly fail (`invalid cancellation proof for set-cell`), so that axis could not be bisected without rewriting the base contract. No code on the failing path (command ingress, typed-operation pump, retained accounting) reads those declarations. Window rendering is not involved: the starving phase is ingress, and `turn phase render` shows `delta 0`.
- No baseline at HEAD was possible (shared worktree, no checkout, no second worktree). The earlier logs of this ticket (`more-transitional.txt`, 18:39) already show the same two failures as soon as the first transitional compile of the day, so the failures do not start with the mode-tools or Source-window work.
- `natural_media_save_reopens_the_same_workbook` was added on 2026-12-04 (commit c7d39e7de94). Its premise is that `MediaOut` on the instance that just completed `MediaIn` returns the imported workbook. `MediaIn` of the natural port resolves to `MediaConsumption::DocumentLoad` (a `LoadDocument` effect the harness only counts, see `load_documents`), and `produce_media` encodes `history.cache` after `refresh_cache`. Whether the harness completes the load before `MediaOut` is not shown by any passing log in the ticket; the failure is independent of the UI declarations (the Strict and Base editors have no equivalent test). Not verified further.

## Decision

No XLSX change, no budget change: the two expectations are right (a small workbook must open under the interactive grant in far fewer than 512 turns, and a save must reopen the same workbook), and the XLSX editors do not cause the starvation. The root fix belongs to the framework pump and the owner of that in-flight work: give the typed-operation continuation a guaranteed reserve (or run it before or interleaved with a pending command page) so it is never entered with at most the receiving-scope headroom while the pending command only re-offers its page; then add a unit law beside `a_turn_without_items_beyond_the_scope_headroom_ends_unfunded_and_uncounted` where ingress spends 54 of 64 items. I did not edit that file because another agent has uncommitted changes in it and the raster agent is on the same finding.

## Housekeeping

- Both test crates were blocked by the host guard at 29 GiB free (needs 30) with no compile running; to unblock it I deleted only rebuildable build-script outputs of unrelated crates under the ticket's private target (`.cache/b/tmp/xlsx-align/build/debug/build/semio-hub-*`, `semio-renderer-*`, `semio-s-artifact-stdio-semio-*`, a few others), about 9 GiB. They are regenerated on demand.
- Logs are in the session scratchpad, not in the ticket.
