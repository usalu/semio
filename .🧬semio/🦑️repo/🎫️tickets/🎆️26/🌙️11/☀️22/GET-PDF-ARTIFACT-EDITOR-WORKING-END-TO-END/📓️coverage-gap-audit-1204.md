# 📓 Coverage Gap Audit 1204

Read-only audit of the PDF 1.7 editor acceptance evidence in this ticket. No files were modified except this report.

## Scope

- Newest full e2e report with verdicts: `🗑️generated/a-Vjr3cb/report.json` (2026-12-04 06:21 UTC, stages `e2e` only, `pass: false`, 976 verdicts).
- Newer runs, none usable for coverage:
  - `🗑️generated/a-ov0fzA/report.json` (15:52 UTC, inventory only, passes, no verdicts).
  - `🗑️generated/a-aFeUH3/report.json` (14:48 UTC, cancelled, see section 2).
  - `🗑️generated/a-xkS7uD/report.json` (14:35 UTC, "Official PDF host is not ready", no verdicts).
- Inventory: `acceptance-features.json` (163 features), `acceptance-coverage.mjs` (status rules), `acceptance.ts` (suites).
- Coverage totals for `a-Vjr3cb`: 125 passed, 31 unproven, 1 failed (`set-info`), 6 excluded.

## 1. Features with no covering step

- Inventory level: no feature is without steps unless excluded. Excluded (not counted as gaps): `historyEditUseSelection`, `recordTutorial`, `noteShellCommand`, `hostEvent`, `canvasPointerMove`, `canvasPointerUp`.
- Run level, the 31 unproven features have at least one step pattern with zero matching verdicts:
  - English document branch never ran its feature steps. `en: open doc.pdf` failed (section 2), so the en steps were not produced. Affected: `set-language`, `set-page-layout`, `set-page-mode`, `set-outline`, `set-mark-info`, `set-metadata`, `set-viewer-preferences`, `set-open-action`, `set-document-id`, `set-named-destination`, `remove-named-destination`, `set-embedded-file`, `remove-embedded-file`, `set-output-intent`, `set-catalog-entry`, `set-trailer-entry`, `set-entry`, `set-extra-entry`, `set-optional-content`, `set-indirect-object`, `set-info-field`. The `set-info` feature also fails on the same cause.
  - Saved-file oracle steps for en docA and inline never passed (`docA-en` and `inline-en` save failed), so `object-pane-document-fields` and `thumb-text-layer-title` are unproven.
  - Native verdicts are absent because this run did not include the `gates` stage: `set-page` (`revision-guarded page draft...`), `paste` (`all seven Paste anchors...`), `import-local-image` (`PNG import publishes...`).
  - Connected verdicts are absent because `PDF_ACCEPTANCE_CONNECTED_REPORT` was not set: `presence-pointer`, `presence-pointer-leave`, `presence-caret`, `presence-caret-clear`, and the `exportMediaFile` pattern `chrome Save runs the native PDF export...`.

## 2. Failed steps in the most recent report (`a-Vjr3cb`)

Failing checks: `e2e suite-document` (exit 1) and `e2e suite-views` (exit 1). All other suites and all oracles exited 0.

| Suite | Step | Failure evidence |
|---|---|---|
| document | `en: open doc.pdf` | `shell.documentTransfer.file-open-failed` "doc.pdf" could not be opened; the current document is unchanged. Repeated in flakes. Root cause of the en branch gap. |
| document | `en: open doc.pdf for invalid inputs` | same open failure |
| document | `en: open doc.pdf for inline fields` | same open failure |
| document | `en: clear author: applies visibly, undo reverts, redo reapplies` | Title/Subject change not applied (doc unchanged after failed open). Maps to feature `set-info` (failed). |
| document | `docA-en` | `shell.documentTransfer.file-save-failed` / `natural-file.archive-not-persisted` |
| document | `inline-en` | same save failure |
| document | `de: undo reverts and redo restores the last inline edit` | Evidence records only readback `undone: fr-CH`, `redone: fr-CH`; no expected value recorded, so the reason is not stated in the report |
| views | `deti-de: no console errors beyond the intended refusals` | Unexpected console error `[backbone-worker] folder poll failed os.config.local-catalog ... fetchWithTimeout: timed out after 15000ms`. This step maps to no feature in the inventory, so coverage does not show it. |

Other runs:
- `a-aFeUH3` (14:48 UTC): cancelled (SIGTERM, journey exit 143). `journey/journey.json` was never written (ENOENT), so no journey verdicts exist.
- `a-xkS7uD` (14:35 UTC): `Official PDF host is not ready`. No e2e verdicts.
- `a-oiMlCN` (02:12 UTC): `PDF host exited with 1`. Bun failed loading the vite config: `Export named 'uploadBlobSizeV1' not found` in the unit-cache fleet wire module. This is a module export break, not a PDF feature result.
- Ad-hoc journeys outside the acceptance report: `history-receipts-1204` (2 failing: `redo set-viewer-preferences fitWindow did not publish its history move`, en and de) and `history-cursor-1204` (4 failing: `undo pdf-page-language did not reach history cursor 16`, `undo clear author did not reach history cursor 2` en and de, `Object pane XMP metadata did not publish an edit` inline-de).

## 3. Features covered only by native/Rust or connected tests (no browser step)

- `set-page` (Set Page Text): only `^native:` pattern. Native gate not run in `a-Vjr3cb`.
- `presence-pointer`, `presence-pointer-leave`, `presence-caret`, `presence-caret-clear` (Show/Hide Pointer and Caret to Peers): only `^connected:` patterns. These are not in any browser suite in `acceptance.ts`.

Features with both browser and native/connected steps, where the native or connected part is unproven: `import-local-image`, `paste`, `exportMediaFile`.

## Notes

- The `set-info` pattern for en shares the failure of the en open step; the `clear author` label used in `sweep-document.ts` (line 124) is the feature name, not the id, but the verdict still matches the `set-info` feature pattern.
- Fix priority: the en `doc.pdf` open failure (section 2) explains most of the 32 non-passing features.
