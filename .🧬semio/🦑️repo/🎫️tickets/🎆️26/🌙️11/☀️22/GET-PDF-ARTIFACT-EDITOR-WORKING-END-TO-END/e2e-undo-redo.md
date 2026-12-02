# E2E undo/redo failures: harness, not app

Verdict: the app undoes and redoes correctly. The ~40 content `undone false` and ~65 document `redoGap` verdicts came from the harness. No Rust change and no wasm rebuild are needed.

## Cause 1: `press("undo"|"redo")` found no row
The command migration moved edit verbs to footer Command rows. Undo and redo stayed app actions with `kind: "history"` (keys `mod+z`, `mod+shift+z`). They no longer render in `[data-slot="window-action-pane"]`, which lists only window-kind actions (copy, zoom, search, ...).
They now render in the History panel, as treeitem `panel:framework.panel.history/framework.history.<verb>` after the footer tab `framework.panel.history` is toggled open.
`journey-kit.ts` `press` looked for `action.undo` in the Actions rail and returned `"absent"`. The harness never pressed undo. `undone false` was the unchanged document.
Probe run: `insert-text`, then a click on the History panel Undo row. The text layer reverted within 500 ms.

Fix in `journey-kit.ts`: `verbsOf` reads the served descriptor once for command ids and history action ids. `press(id)` for a history verb opens the History tab if its row is absent, waits for the row, then clicks it. Every sweep that presses undo or redo (content, document, views undo-rail, annotations, journey) now uses this path.

Result: `sweep-content.ts content-en` has 13/13 apply/undo/redo cycles passing (insert-text, insert-rectangle, insert-line, set-text, move, resize, set-fill, set-stroke, set-font, set-font-size, set-image, delete), plus the content-rail Save oracle.

## Cause 2: document `redoGap` counted its own command form
`sweep-document.ts` `snap` excluded only ids containing `action.`. Command argument inputs are `command.<key>.<verb>.arg.<arg>`. The form is open after Execute and closes on undo, so it showed up as a redo "removal". The filter now excludes `action.` and `command.` ids.
Result: in a `docA-en` subset (set-info, set-page-layout, set-page-mode, set-mark-info, set-metadata, set-document-id) all 6 cycles pass, plus the Save oracle, the redone-Save oracle, the reopen check and the second-generation save.
One failure in that subset, `docA-all-undone` oracle, is not undo/redo: the oracle subprocess logged `uv waits for machine capacity`. `ONLY=` also leaves the all-undone baseline incomplete. Re-check it in the full rerun.

## Other findings
- Browser-closed during my runs was the warden SIGKILL of browsers without a capacity grant (the coordinator's finding). Run suites with `repo capacity run --memory=2048 -- …` or `T/run-suite.ts`.
- Not tested: de locale, the views undo-rail/undo-keys steps, and a full document suite run. The History panel route is the same for them.
- Native tests were not changed. Undo and redo of command-dispatched edits are already covered by `registered_pdf_draft_publishes_once_refuses_stale_and_undoes_redoes` and `registered_pdf_page_edit_publishes_and_undoes_redoes`.

## Files
- `journey-kit.ts`: history verbs pressed through the History panel.
- `sweep-document.ts`: `snap` ignores command form inputs.
