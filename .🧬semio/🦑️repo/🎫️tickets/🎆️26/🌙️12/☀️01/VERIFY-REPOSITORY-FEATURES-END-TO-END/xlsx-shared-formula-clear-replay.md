# XLSX Shared Formula Clear Replay

The browser audit found that committing a blank value in an unstyled shared-formula master can remove that cell. If the remaining formulas retain their shared IDs, their expressions depend on a master that no longer exists. Cached values can still look correct.

The optional `--clear-shared-formula-master` replay starts with A1 `=C1+1` and B1 `=D1+1`. It clears A1 through the editor, checks B1, saves, creates a separate unsaved value, then reopens the saved workbook and checks both cells. The gate pins the served Office WebAssembly digest, checks the official schemas, and compares the underlying formulas and cached values. It requires the saved B1 to carry its own translated expression.

The fixture builder and independent oracle passed for Strict and Transitional. Both official schemas accepted the synthetic result with a materialized B1 and also accepted the deliberately orphaned B1. The logical oracle rejected the orphan in both formats despite its cached value. Calamine matched the expected edited and unchanged cached cells in both valid synthetic results. TypeScript parsing and combined replay preflight also passed. The product fix, registered native suite and fresh browser replay are still in progress.

## Pending Chromium run now verifies undo and redo

The shared-formula replay clears A1 and checks that B1 stays readable, invokes the shell Undo action, checks both rendered cells and downloads a separate undo workbook. It then invokes Redo and continues the existing clear/save/reopen checks. The independent undo oracle validates the saved ECMA profile and exact XML for A1 and B1, including the shared index and master range, plus all logical worksheet values with Calamine.

The Strict and Transitional fixture controls passed. Changing both shared indexes from 0 to 3 left the logical-cell comparison intact and was rejected by the exact cell check in both profiles. The updated Chromium journey transpiled with Bun. The live Office build has not yet published a current core, so no browser Undo or Redo result exists for this run.
