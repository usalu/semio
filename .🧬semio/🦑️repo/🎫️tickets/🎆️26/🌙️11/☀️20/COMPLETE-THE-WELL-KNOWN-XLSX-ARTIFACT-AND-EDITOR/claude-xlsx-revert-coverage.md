# XLSX history coverage: revertToCommand (2026-11-29)

## Status: written, NOT RUN

`e2e-revert.ts` exists and parses (`bun build --no-bundle` succeeds). It was not run in en or de: `final-pass.sh` (pid 47289) was still in its acceptance phase when my wait limit (about 40 minutes) ran out, and the task forbids opening a browser against http://127.0.0.1:6073/ while it runs. Last `final-pass.log` lines: `start 21:56:57`, `wasm rebuild exit=0 22:17:50`. No result exists, neither green nor red.

Run with (after final-pass.sh ends): `$BUN e2e-revert.ts en http://127.0.0.1:6073/` then `de`. BUN is the path from `xlsx-acceptance.sh` line 8.

## What e2e-revert.ts does (all through the UI)

1. Boot, open `formulaWorkbook()` through the picker, raise the History panel (`matrix.raiseHistory`).
2. Base state check: Calc A1=2, A2=3, D2 empty.
3. Three edits through `setCell`: A1=10, A2=20, D2=third. After each, a new `framework.history.entry.<seq>` row must appear (rows tracked by diffing the ledger, so no label guessing). Fails if an edit adds no row.
4. Right-click the first edit's row, choose menu item Backwards (en) / "Zurück bis hier" (de), exactly one such item required.
5. Assertions after revert: A1=10, A2=3, D2 empty within 30 s; ledger grows by exactly one row; no earlier row id dropped; the new row has the highest seq; later edit rows still listed.
6. Save, then openpyxl and `formulas` via `oracle()`: A1=10, A2=3, D2 absent, B1 cache 20, B2 cache 6.
7. Cmd/Ctrl+Z (undo of the revert): A1=10, A2=20, D2=third within 30 s. Save again, oracle: same cells, B2 cache 40.
8. Faults check (harness fault list).

Failure handling: no retries and no loosened assertions. On a failed precondition, or a revert/undo that does not settle, it prints the visible notices, console tail and open menu items, and writes `🗑️generated/revert/<locale>/failure.png` and `failure.json`. Verdicts go to `verdicts.json` and `table.md` in the same folder; exit code is 1 if anything failed.

Unverified assumptions (could make the first run red for reasons in the script, not the product): the panel does not cover the grid enough to block cell input; right-click on a row opens the Backwards menu (as in the PDF sweep `revertToCommand`, line 988); ledger rows in the xlsx editor are keyed `framework.history.entry.<seq>` as in the PDF case; the "later rows still listed" check assumes applied-but-reverted rows stay in the ledger.

## History features the xlsx suites do not exercise

Framework list verified in source: `history_action_definitions()` in `🧰️framework/🔨️modules/🛂️manifest/🕹️actions/⏪️history-and-host-event-actions/🦀️.rs` (seven verbs, plus unit test `history_action_definitions_are_the_seven_lane_verbs`), `SET_HISTORY_COMMAND_FILTER_ACTION_ID`, `NOTE_SHELL_COMMAND_ACTION_ID`; shell ids in `FRAMEWORK_RESERVED_ACTION_IDS` (`🆔️action-ids/🟦️.ts`); panel structure in `⏪️time-travel/🪟️panel/🛬️lifted/🎮️command/🦀️.rs` (ids `framework.history.{undo,redo,commit,checkout,create,filter.control,checkin,alternatives,editor}`).

Method: grep of `e2e-*.ts`, `xlsx-acceptance.sh`, `final-pass.sh` for each id (verified, zero hits except undo/redo), plus the generic artifact-acceptance browser suite.

| Feature | Covered by xlsx suites? |
|---|---|
| undo, redo (rail and mod+z) | Yes: e2e-features, e2e-journey (verified) |
| revertToCommand | No before this file (not yet run) |
| commitCheckpoint, explicit check-in (`#s-checkin`) | No. The generic acceptance matrix excludes checkpoint verbs from its scan (`mutateUndoRedo` regex), so none |
| createAlternative, switchAlternative | No |
| checkoutCheckpoint | No |
| setHistoryCommandFilter (All / Without Mutations / Only Mutations) | No |
| History edit rows (edit a past mutation, accept, withdraw, restore, supersede) | No (the one "restore" hit in e2e-features is an unrelated cache message) |
| noteShellCommand rows (Open File, Save notes in the ledger, row content) | No explicit assertion |
| History panel row content for xlsx cell edits (label, mutation children) | Only the generic `witness` edit counter in the acceptance matrix; no xlsx suite reads rows |
| Viewer role (read-only panel, no Backwards) | No |
| Persistence of history across reload/reopen | Not checked (F22/F23 check cells only) |

Not verified: the in-panel undo/redo buttons versus keyboard (only keyboard and rail are used by xlsx suites); whether the xlsx editor supports history edit at all.
