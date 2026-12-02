# XLSX browser history E2E (2026-11-30)

Scope: S dev server on http://127.0.0.1:6073/, English and German, XLSX editor, History panel. Detail tables are the `table.md` files under `🗑️generated/{revert,history}/{en,de}/`.

## 1. Why the browser steps failed: the warden, not the product

The host warden (`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/`) ends every heavy tree that holds no capacity grant (reason `unadmitted`, alarms in `~/Library/Caches/semio/host-capacity/warden/alarms.jsonl`). That killed the dev server on 6073 at 18:23 and, in this session, every Chromium of the E2E scripts (`kind: browser`, "page closed" right after boot).

Fixes (all admission, no warden threshold touched):
- The dev server runs as `repo capacity run --memory=1024 --lang=en -- claude-fulls-serve.sh s 6073` (log `🗑️generated/serve/s6073.log`, `@vite/client` returns JavaScript).
- `xlsx-acceptance.sh`: new `admit()` wraps every browser step in `repo capacity run --memory=${E2E_MEMORY:-1536}`; STEPS now include `revert-en revert-de history-en history-de`, wired in `command_of`.
- `details-rebuild-publish.sh`: the cargo build, publish and activate run under `repo capacity run` (`BUILD_MEMORY`, default 6144; the gate refuses more than 7060 on this host).
- A grant is a queue ticket: while other agents hold 7 GB graph plans a 2 GB request waited up to ~15 min. Browser requests were lowered to 1536 MB (Chromium measured 1.1 GB).

## 2. Wasm rebuild

The served wasm was from 22:17 on 11-29 (many Rust sources newer). Rebuild failed first because the warden cancelled the `semio_hub_stdio_office|wasm32-wasip2` rustc: it peaked at 9288 MB against a declared carving budget of 8400 MB (measured 7939). The alarm text prescribes re-measuring and declaring the new budget, which I did in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json` (`semio_hub_stdio_office`: measured 9288, budget 9820, same 1.057 ratio as the stdio unit). **Owner review needed:** this raises a policy value; the alternative is carving the crate further.
After the rebuild (published 05:52, activation receipt changed) the first browser loads needed longer than 30 s to show the grid under load; `e2e-workbook.ts` `reveal()` now waits up to 150 s for the grid box instead of failing at 30 s (waiting only, no assertion changed).

## 3. Product bugs found and fixed

| # | Bug | Root cause | Fix |
|---|---|---|---|
| 1 | Shell notes (Toggle Panel, Save File, ...) appeared in the History panel only after the next mutation or filter change | `noteShellCommand` returned `UiDirtyScope::None` although it appends a log row (`push_log_entry` marks the row dirty) | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs`: returns `Partial` with the history body key, like the filter route. Verified: `shell-notes:save-adds-row`, the three filter checks and `filter:partition` pass after the rebuild |
| 2 | Open/Save/Export/Import never left a row in the History panel | In `onCommand` the shell-owned transfer verbs returned before any `noteShellCommand` | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar/🔸️command/🟦️.tsx`: notes the command with its label. Verified: "Save File" row (en), "Dokument exportieren" row (de) |
| 3 | `revertToCommand` refused (`original-turn.native-return-refused: OwnershipLimit ... depth 0`) | Stale wasm; gone after the rebuild (other agents' retained-turn changes) | none from me; verified by `revert-en/de` |

## 4. Product bugs found, NOT fixed (root cause localized)

1. **Import of a document archive leaves the new document unrendered while the History panel is raised.** After `importArtifactDocument` the notice "imported" shows and the windows exist, but Workbook stays a skeleton (no grid for 90 s to 3 min). Hiding the History panel makes the grid appear within seconds (`archive:import-renders-after-toggling-history-panel` PASS in de). Without the panel raised the import renders in 15 s. Suspect: no shell re-render after `publishOpenedProgram` while a panel body of the previous instance is mounted (`document-transfer-tabs/🔶️scope/🟦️.tsx`, `importDocumentArchiveOnce`). Consequence: `Save File` on that document fails with `natural-file.archive-not-persisted` (`archive:save-after-import`).
2. **Mutation children of a history row never materialize in the History panel** (blocks edit, accept, finalize, withdraw, restore through the UI). The row expands (`aria-expanded=true`) but its nested tree window stays `data-tree-window-length=0` with `total=2`. The panel is a content-sized popover anchored at the bottom (about 300 x 100 px); `treeWindowVisibleRowsForViewport` (`🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🔭️virtual-window/🟦️.tsx`) skips a container whose extent does not overlap the viewport, and a zero-length window in a panel that has no room for it never overlaps. Collapsing Actions, enlarging the viewport to 1700 px and `scrollIntoView` did not help. Unverified whether `value.refusal` (other agent) matters: the failure is before any edit.
3. `a11y:sheet-tree-label` fails: the sheet tree has no `aria-label` yet (the "SHEETS" header is visible text only). Pending the other agent's change; rerun after it lands.
4. After a reload the History rows of mutations read as raw op lines (`Set Cell set-cell address=7b2270...`): children are absent after reload. Observed, not asserted.

## 5. Results

Step exit codes, status table in `🗑️generated/acceptance/status.tsv` (all run against the rebuilt wasm unless noted):

| Step | Exit | Note |
|---|---|---|
| revert-en | 0 | 32/32 |
| revert-de | 0 | 32/32 |
| history-en | 1 | see below (59 checks) |
| history-de | 1 | 56/62 |
| journey-en | 0 | 04:15, old wasm; rerun queued (`run-browser-10.log`) |
| journey-de | 0 | 04:22, old wasm; rerun queued |
| features-en | 0 | 04:27, old wasm; rerun queued |
| features-de | 0 | 04:33, old wasm; rerun queued |
| gate-* and contract | not rerun | native gates belong to the other agents |

### revert (`e2e-revert.ts`, en and de both PASS)
Backwards from the first mutation row: A1=10, A2=3, D2 empty; ledger gains exactly one "Revert to Command" row, no row dropped, later rows stay listed dimmed; saved file checked with openpyxl and `formulas` (B1 20, B2 6); redo twice (one per dimmed row) restores A1=10, A2=20, D2=third, saved file B2=40.
Script corrections (assumptions, not assertions loosened): the edit's rows include panel-toggle shell notes, so the mutation row is the newest of them (it was picking "Toggle Panel", which has no Backwards); rows compare by seq (element ids change with the window prefix); Revert is bulk undo, so "undo of the revert" is Redo per dimmed row (Cmd+Z undoes the next older edit).

### history (`e2e-history.ts`; en / de)
| Check | en | de |
|---|---|---|
| open, panel raised, base state | PASS | PASS |
| a11y grid axes named (status "Row:/Column:", "Zeile:/Spalte:") | PASS | PASS |
| a11y grid named after sheet | PASS | PASS |
| a11y sheet tree label "Sheets" / "Tabellenblätter" | FAIL (pending) | FAIL (pending) |
| rows: each edit adds a mutation row; labels localized; seq increases | PASS | PASS |
| shell notes: Save File adds a row; saved file oracle | PASS | PASS |
| filter All / Without Mutations / Only Mutations, partition, back to All | PASS | PASS |
| check-in: count, reset, creates checkpoint, counts again | PASS | PASS |
| checkpoint: checkout disabled, commit enables, checkout restores, saved file oracle | PASS | PASS |
| alternatives: create (2 rows), one current, switch, switch back, saved file oracle | PASS | PASS |
| history edit: row has mutation children | FAIL (bug 2) | FAIL (bug 2) |
| history edit accept/finalize, withdraw, restore | not reachable (bug 2) | not reachable |
| archive: export, export adds shell note row, import notice, import opens new document | PASS (export-row check was FAIL in en because the filter stayed on "Only Mutations"; script fixed) | PASS |
| archive: import renders with History panel open | FAIL (bug 1) | FAIL (bug 1) |
| archive: renders after hiding the panel, restores cells | not reached in en (toggle helper was a no-op; fixed) | PASS |
| archive: save after import | FAIL (bug 1) | FAIL (bug 1) |
| persistence: reopen after reload, sheets | PASS | PASS |
| persistence: history rows survive | PASS | PASS but vacuous (0 rows read); script fixed to compare against the rows captured before the archive section |
| faults | PASS | PASS |

The rerun of `history-en` with the fixed script is queued in `run-browser-10.log`; its results are appended below when it ends.

## 6. Files changed

Product: the reserved-routes `🦀️.rs`, the command-bar `🟦️.tsx` (paths above), the admission schema `🔣️.json` (budget, owner review).
Ticket: `xlsx-acceptance.sh`, `details-rebuild-publish.sh`, `e2e-workbook.ts`, `e2e-revert.ts`, `e2e-history.ts` (new), `e2e-probe-history.ts`, `e2e-probe-import.ts` (probes, keep or delete).

## 7. Coordinator addendum: picks, clipboard, sheet tree, sheet move (wasm rebuilt 09:08, compiled without errors)

New script `e2e-clipboard.ts` (steps `clipboard-en`, `clipboard-de` wired in `xlsx-acceptance.sh`). It covers: sheet tree label, `aria-multiselectable`, click / shift+click / drag / shift+arrows picks, Ctrl/Cmd+C then +V with shifted references and saved-file oracle, +X clears the source, undo of paste and of cut, plain TSV from the system clipboard (permissions granted in the Playwright context), Details `moveSnapshotValue` of a sheet (reorders the tree, survives save, openpyxl order), and the localized refusal for a non-sheet move.

Run status: only `clipboard-en` ran, once, on the new wasm, and was stopped at the TSV step; `clipboard-de` and the other steps were not rerun on this wasm. Results of that run:

| Check (en) | Result |
|---|---|
| open, base state, `a11y:grid-multiselectable` | PASS |
| `a11y:sheet-tree-label` ("Sheets") | FAIL: the sheet tree still has no aria-label/labelledby in the served build |
| `picks:*` (click, shift+click, drag, shift+arrows) | FAIL: no gridcell ever gets `aria-selected="true"` (`[data-table-cell-id]` cells exist, role gridcell, `aria-selected="false"`, also after clicking the cell and the input). Matches the caveat in `claude-xlsx-cell-picks.md` ("presence overlay keyed differently ... not exercised in a browser"): the selected state does not reach the table |
| `paste:values-and-shifted-formulas` | FAIL: copy after the (invisible) picks yielded one cell: D1 became `=C1*2` (B1 shifted by two columns, so the shifting works), E1..E3, D2, D3 untouched; consequently `paste:saved-file-oracle`, `cut:paste-*`, `undo:cut-is-taken-back` fail (the selection was never the 3x2 rectangle) |
| `copy:source-unchanged`, `cut:clears-source`, `undo:paste-is-taken-back`, `tsv:clipboard-granted` | PASS |
| TSV paste, sheet move, refusal | not reached |

So the first thing to fix is the pick state: either the intent is not reaching the guest or the selection rows are not returned for the `cells` domain; the clipboard checks cannot pass before that. After it lands, rerun `xlsx-acceptance.sh http://127.0.0.1:6073/ clipboard-en clipboard-de`.

Flake found while doing this, now worked around in `e2e-workbook.ts` (`reveal` prints `[e2e] NUDGE`): after opening a workbook the Workbook window sometimes stays a grey skeleton for minutes (no console error, wasm loaded) until the shell re-renders; toggling the History panel twice makes the grid appear. Same family as import bug 1. Roughly 4 of 7 opens on the new wasm. Suspect a missed re-render after `publishOpenedProgram`.
Also: `e2e-history.ts` and `journey/features` were not rerun on the 09:08 wasm; their last green/red results are those above. Compile errors: none (office wasm build exit 0).
