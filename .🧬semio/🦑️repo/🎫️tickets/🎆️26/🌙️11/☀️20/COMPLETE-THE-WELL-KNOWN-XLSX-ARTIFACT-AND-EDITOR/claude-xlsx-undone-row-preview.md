# XLSX history: undone rows show localized mutation rows (2026-11-30)

## Problem
A history row of an edit that is not applied now (undone by checkpoint checkout, alternative switch or history undo) had no mutation children, because `history_row` read them only through `applied_edit_mutations`. The panel then fell back to the printed op lines (`set-cell address=...`) as the row description: unlocalized, not accessible.

## Fix (framework, Rust)
- `🎮️command/🛬️lifted/⏪️time-travel/🦀️.rs`: new `history_undone_mutation_views::<A>(edit, labelled, skip, from, take)`. It builds a `store::AppliedMutation` per operation of the persisted edit (ids from `mutation_ids_for_edit`, no supersession) and runs it through the same `history_mutation_view_of` and artifact describer (`SemanticMutation::label`) that applied rows use. Only state differs: `editable` and `withdrawable` are false, no outcome, no supersession.
- `🧵️instance/👷️jobs/📥️staging/📨️dispatch/🦀️.rs` (`history_row`): an edit without an applied position takes its mutation rows from that function (first `HISTORY_ROW_MUTATION_ROWS`). The panel then shows no raw description because `mutations` is non-empty.
- `🧵️instance/🪆️children/📥️staging/⏪️time-travel/🦀️.rs` (`history_mutation_pages`): rows past the projection of an undone edit are paged from the same function, so the window never shows an "unavailable" row.

## Tests
- Native: `an_undone_edit_row_shows_the_same_localized_mutation_rows_as_the_applied_one` (`🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-4/📚️archive-load-reload-and-revert/🦀️.rs`): applied row, then checkout, same row is unapplied with identical mutation count, ids, op index and en/de labels; not editable/withdrawable. Run through `claude-undone-native.sh` (package `semio-plugin-tests-14-2`): 1 passed.
- Browser: `persistence:no-history-row-shows-a-raw-operation-line` in `e2e-history.ts` (live and reloaded ledgers, en and de; also requires dimmed mutation rows to exist so it is not vacuous).

## Results
- Native test: exit 0 (1 passed).
- wasm rebuild and publish (`details-rebuild-publish.sh`): exit 0.
- `e2e-history.ts en`: exit 0, new check PASS (raw rows [], undone mutation rows live 3, reloaded 3).
- `e2e-history.ts de`: `RESULT PASS 69/69` including the new check (raw rows [], 3 live, 3 reloaded). The numeric exit code was not captured because my status-writing subshell was killed by a pkill of mine; the run itself finished with RESULT PASS.
- Logs: `🗑️generated/hist-{en,de}-undone.log`, `🗑️generated/claude-undone/`.
