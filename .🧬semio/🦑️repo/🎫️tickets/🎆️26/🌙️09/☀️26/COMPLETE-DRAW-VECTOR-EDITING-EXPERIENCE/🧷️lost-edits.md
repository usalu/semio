# 🧷️ The 34 "LOST" edits of `check-applied.py`, read by what they do (a9ff, 27 December, 17:35; reading only)

**a** lost, a person would feel it · **b** replaced, the effect lives elsewhere · **c** not needed. "By" is only named where it is known; the sync does not say which machine.

| List, edit | File | | Reason |
|---|---|---|---|
| guest-callers-after-merge 4, 5 | `ShellHost/🟦️.tsx` | **a** | the footer's Export calls `exportDocumentArchive` directly, and it reads the document without waiting for a stroke still in the gesture lanes: the file can miss it |
| undo-truth 36, 37 | `…/🧭️input-funnel/🟦️.ts` | **a** | a screen reader is told "undone" also when there is nothing to step |
| e4-storage-limit 1.5, 1.6, 1.8 | `…/🔶️scope/🟦️.tsx`, transfer notices | b | the case is still possible only if the store took more than 65,536 operations, which it refuses before recording; and the export now proves itself by opening the exact archive in a throw-away app (`inspectPortableArchiveV1`): a failure stops the export with `export-beyond-reader` |
| e4-storage-limit 1.11 | command bar | c | false alarm (coordinator) |
| e4-import-and-export-size 1.2 | `…/📥️document-load-effects` | b | an import that changed nothing is still told `import-failed` (line 413, by byte comparison) |
| e4-import-and-export-size 1.11 | `…/⚡️host-effects` | b | only an import; the size sentence is used inside `📤️export-effects` |
| import-kept 8 | `…/🔶️scope` | b | still keeps the imported program, and now says when the original was not kept |
| admission-stall-ends 1.1 (Rust) | retained command | b | `session_admission_wait` moved to `🔄️full-operation/🦀️.rs:920`, used |
| undo-truth 10 (Rust) | reserved routes | b | by me, 04:47: the other side's `app.history.*` codes with EN and DE texts |
| tool-choice 1, 3, 8, 10, 11, 14, 16 | canvas, dispatch, view state | b | another machine's design (09:23): `🧰️tool-choice` and `🙋️author-choice`: release order, overtaken answers (`view-state-effects:52`), keyboard and button choices noted |
| browser-store-library 3, 5 | canvas footer, search | b | the library comes from a per-shell factory (`documentsForShellV1`) |
| storage-blocked 4, 9 | library shell | b | `unstored` is in the view state and shows a status row (line 783) |
| takeover-quiet 6 | library shell | b | `settleForHandoverV1` imported and used |
| commit-order 4, 13 | turn drive, tool activation | b | `createCommitOrderV1` and `commitSettled` are used |
| nudge-hold 53, 54, 57 | check-in, hub port | b | held commands are the keyboard's (`core.keyboard.held.commitFor`, host mode line 210) |
| nudge-hold 55 | backbone events | c | false alarm (coordinator) |
| cover-focus 3 | document switch | b | `returnsFocusV1` is used by the input-order cover |
| utility-group-labels 12 | generated manifest types | c | generated: Rust has `utility_groups`; until the next generation the TypeScript type lacks the field that `🌳️tree-windows` reads (a type error, nothing a person sees) |
| fresh-history 15 | library schema | c | the words are used by the shell; the schema constant only checks them |

**List `restore-lost-effects`** (not applied): the two **a**: the export waits for the gesture lanes; the announcement is silent when nothing can be stepped. TypeScript only. No new law: both need the running shell.

## Restored (27.12., 17:44)

`restore-lost-effects` and `restore-lost-effects-media`, applied. Export of the document, "Save as document", the file save and the picture export wait for the gestures still queued (the picture export does not wait inside a gesture turn, which the input funnel awaits); undo and redo are announced only when the history can take the step. Law: `input-funnel/🧪️tests/🚪️guest-callers` (reads the source; it does not run a stroke). No sign that the wait was taken out on purpose: the four commits of 25.–27.12. never had it at the footer's Export, and the law's own list still said it waits.

## Rewritten since (read 27.12., 18:45–18:52)

117 edits whose old and new text are both gone: 2 in tooling and tests, 115 in product files. 68 of these still have every name they added in their file (not each read line by line). The rest was followed to its new place.

Effect found elsewhere or redesigned: picture reduction on import (the file is gone; pictures are stored as blobs, limit 16,777,216 px), history read limits (`HistoryReadLimits::DOCUMENT`), the notice of a full history (`batch_admission_fault`), utility group labels, focus return after the cover, pencil/brush/eraser keeping every sample, the browser binding of a kept program (`keepInBrowserV1`), tool choice and held keys (judged with the lost edits).

Open: the generated manifest type has neither `repeatMerges` nor `utilityGroups`, both read by the shell; a type error until the types are generated again.
