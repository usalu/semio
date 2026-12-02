# XLSX window/mount fixes: History children, skeleton editor, import, finalize dialog (2026-11-30)

Root causes are all host (TypeScript, served live by the dev server); no Rust or guest code changed, so no wasm rebuild was needed. The earlier suspicion (guest window ledger `TreeWindows::seated`) was checked and ruled out for bug 2: the request shape the host files is answered correctly once it reaches the guest; it never reached it.

## Bug 2: mutation children never appear under a history row

Symptom: nested window `data-tree-window-length=0` of `total=2`; the container sat inside the viewport (rect 923+48 in viewport 679+321), so it was not the viewport-overlap rule.

Root cause: panel tabs of a spawned program (the xlsx editor is `stdio-office-<n>`) were addressed with the plain guest body key (`framework.history`). `treeWindowViewFieldsOfProgramV1` hands a spawned program only requests whose body key is namespaced `${spawnedId}::...`, so every tree window request of a spawned program's panel (open row, offset, rows) was dropped; the first-paint default drew the commands section, a host-opened row stayed closed in the guest. Windows (Workbook, Details) worked because their body key is the namespaced window id. The refresh of such a panel also went to the session app instead of the spawned program.

Fix:
- `🏛️ShellHost/🪟️spawned-program/🟦️.ts`: `spawnedPanelBodyKeyV1` (namespaces a panel body key) and `spawnedGuestBodyKeyOfV1` (resolves a namespaced id to a window body or one of the program's own panel body keys).
- `🏛️ShellHost/🧩️shell-core-state/🟦️.ts`: the `treeWindowHost` the panel tabs receive is now a focused-program-scoped wrapper (`panelTreeWindowHost`); window contexts keep the plain host.
- The three `treeWindowViewFieldsOfProgramV1` call sites (`document-services`, `dispatch-target-and-view-state`; `contributions-refresh` is the session path and unchanged) resolve panel body keys.

Verified: `e2e-probe-window.ts`: nested window `len=2/2`, 2 mutation rows (before: `len=0/2`, 0 rows).

## Bugs 5 and 1: editor stays a grey skeleton (after open; after archive import)

Root cause (found with a temporary pass log): `refreshSpawnedUiPass` kept ONE seed (`spawnedLayoutSeedRef`) and ONE refresh cache for all spawned programs. A background refresh of `stdio-office-3` swapped the seed under the pass of the program just opened (`stdio-office-4`), whose finished response was then dropped as stale (`DROP after refreshUi`) and never asked for again, until an unrelated refresh (toggling the History panel) came by.

Fix: `createSpawnedRefreshLedgerV1` (`spawned-program`): seed and cache per program id (`enter`, `current`, `retire`), used by `spawnedRefreshLedgerRef` in `shell-core-state` and `document-services`.

Verified: `e2e-probe-open.ts` (History panel raised, 8 consecutive opens): all 8 render the grid (12 s each, first 25 s); before the fix 3 of 6 stayed a skeleton for more than 60 s. The `[e2e] NUDGE` workaround is removed from `e2e-workbook.ts`. Import with the History panel raised: `archive:import-renders-with-history-panel-open` PASS (en and de).

## Coordinator addendum: history edit, finalize, withdraw/restore, A2 dirty edits, export semantics

1. Finalize dialog never opened for a spawned program. `applyOpenDialogEffect` dropped the `openDialog` effect because the shell's current session is the host (`space#1`) while the effect's base session is the spawned editor (`stdio-office#3`); logged: `current=false`. So the stage sat in "Choose how to finalize" with no choice. Fix: dialogs of a live spawned program are now presented by the primary session but owned by the program: `ShellDialogV1.target.controllerId`, `makeOwnedDialog(…, program)`, the dialog is looked up in the owner's `dialogs` and its choices are dispatched to the owner's controller (`ShellHost/🟦️.tsx`, `host-effects/🎛️view-state-effects`, `hub-port-and-document-backbone`, `dialog-origin`).
2. `e2e-history.ts` corrections (assumptions, not loosened assertions): the Set Cell editor's value field is a JSON cell value (`{"kind":"number",...}`), the script typed `55` (`timeTravel.invalid-input`); the edit now targets the newest mutation row (editing the oldest made a later Set Cell conflict, a real blocking `cell-conflict` outcome, which correctly refuses finalize); Overwrite is matched by its text; Withdraw opens the draft, Restore appears on the row only after the draft is accepted (`refusals.accepted`), so the script presses Accept first.
3. The `A2`/`A1` dirty-edit check failures and `faults` were cascades of the session left open by the aborted history edit (`timeTravel.frozen`, `cell-conflict`); they pass once the edit finalizes.
4. Export semantics: checkout, alternative switch and the Save File oracle already treat the shown state as the document state (`checkpoint:checkout-restores-cells`, `alternatives:saved-file-oracle`). The A1=2 view at export time was not a checkout: it was the history-edit session's preview ("the document before the edited mutation"), because the aborted edit session was still open. An archive captures the committed document (head), never a draft-edit preview, which is the right semantics; with the session finalized or exited before export the shown state and the exported state agree.

## Tests

- `🏛️ShellHost/🪟️spawned-program/🧪️tests/🟦️.test.ts` (bun, 4 tests): panel windows addressed to the owning program only; the former defect (plain key reaches no spawned program); guest id resolution; per-program refresh ledger. `repo test-file`: 4 pass, 0 fail, exit 0.
- Browser: `e2e-probe-window.ts`, `e2e-probe-open.ts`, `e2e-history.ts en|de` (results below).
- Not run: native Rust window-kit/panel tests (the guest was not the cause, nothing changed there); the vitest `ShellHelpers` suite and the `built-node-stores` bun test cannot run on the fleet workers (generated `🤖️generated` modules are absent there, same failure without my change).

## Results

See the chat summary and `🗑️generated/hist-{en,de}7.log` (final runs).
