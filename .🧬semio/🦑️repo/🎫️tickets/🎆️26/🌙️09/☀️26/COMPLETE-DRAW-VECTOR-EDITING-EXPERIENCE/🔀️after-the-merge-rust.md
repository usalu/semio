# 🔀️ Our Rust changes after the merge of the fleet's versions

a9ff, 27 December, about 05:00. Read only; nothing changed, nothing compiled. Compared: live tree against `~/semio-draw-backup-2026-12-23/tree-0257-before-merge`.

**Count now (Rust edits of all lists):** 814 were literally present before the merge, 802 are now. The 12 others come from 3 missing lines, 1 moved file and 2 reformattings. The 03:42 count (1,369 → 1,031) no longer holds; the tree has changed since. No line that a list had removed is back, and no definition is doubled in the 97 Rust files that both a list and the merge touched.

**Not covered:** "present" is not "works". The merge changed 928 framework files (3,316 Rust files in all), and whether our lines still run as before needs a build and the laws.

Verdicts: **a** there in another form · **b** solved differently by the other side · **c** missing · **d** theirs better, drop ours · **=** unchanged.

| # | What (list) | Against | File | Verdict | What stands now; law |
|---|---|---|---|---|---|
| 1 | Undo/redo with nothing to step, or only others' steps, says why (`undo-truth` 10) | a silent button | plugin `…/🧊️reserved-routes/🦀️.rs` 509–516 | **c, silent** | Their arm answers first with `app.history.nothing-to-undo` / `-redo`. **No text exists for these codes**, in the framework or in Draw, so no notice is made and the person sees nothing. Only others' step: `Fault app.history.foreign-step` with an English-only sentence. Our codes and EN/DE texts (`history.nothing-to-undo` …) are still in the kernel and used only at line 361. Theirs is **not** as good. Fix: their arm with our codes, or texts for theirs. No law of this route found. |
| 2 | More than 128 operations in one edit reopen (`history-edit-op-limit`, 8 edits) | data loss | replication `…/🎟️history-limits`, six readers | **d** | Theirs: one `HistoryReadLimits::DOCUMENT` for every reader, with `maximum_fields = MAXIMUM_FIELDS` (65,536). Better than our five copies; no `128` literal left. Laws: `writers_stay_within_the_readers`, `a_drawing_with_one_edit_of_many_operations_opens_again`. Their `HISTORY_MAXIMUM_LIST_ITEMS` (100,000) is used by no writer. |
| 3 | A full history is refused before anything shows (`history-room-open` 4.5, 4.6) | data loss | plugin `…/🤝️group/📦️owner/🦀️.rs` 187, 513 | **b** | `HistoryFull` still becomes its own fault; every other refusal is now a typed `publication_refused` instead of an SDK fault. As good. The other 51 edits of the list are literal. Law: `a_change_the_history_cannot_hold_is_refused_before_it_shows`. |
| 4 | The pencil: a stroke region without a union (`stroke-region-without-union`) | pencil | draw `…/🎬️scene/🎨️paint/🦀️.rs` | **=** | Literal. |
| 5 | The pencil: keeps memory flat, press after a stroke, tools stay | pencil | draw lists; `✋️gesture-laws` | **=** | Literal; the gesture-laws file is byte-equal to the backup. |
| 6 | Picture drawing reopens (`picture-reopen`); paste does not trap (`image-import-loan`) | data loss, trap | maintenance ladder; import-image | **=** | Literal. Neither is proven yet. The ladder file and the archive-load type were changed around them by the other side. |
| 7 | Plan refusal, not a trap (`refusal-phases` 17 of 17, `history-room-gaps`) | data loss, trap | | **=** | Literal. |
| 8 | `picture-bytes-port`, `nudge-hold`, `new-drawing`, `guest-turn-fuel-ceiling`, `load-ends-live-operations` | | | **=** | Literal (named in the 03:42 count as lost; no longer). |
| 9 | A drawing is moved, not copied, into the export media (`trap-encoder-size`) | trap | now plugin `🎞️media/🧾️artifact/🦀️.rs` | **a** | The file moved; `structured_media_artifact` still takes the text (`std::mem::take`). |
| 10 | Hydration stall report (`hydration-retirement-diagnostic`) | diagnosis | store `…/💧️hydration` | **a** | Same report, now also printing `retired`. |
| 11 | Fresh history (`fresh-history` 3, 4) | | store delegating operations; instance root | **a** | Reformatted; every added line is there. |
| 12 | Hand edits 1–5, 7, 8 of `🧾️hand-edits-a1a6.md` | | | **=** | Present. |
| 13 | Hand edit 6 (pencil press law over four sizes) | | `✋️gesture-laws` | **=** | Present (40, 120, 400, 1,400), as before the merge. |
| 14 | Written directly: `write_archive` answers what the folder reads; the SQLite format-step exports; `one-copy` and `refusals` tests; German spelling; the four named test crates | data loss (first) | | **=** | Present. |

Never in the tree, so not lost: the lists not yet applied (the bulk-edit laws and A, the support crate).

## Next, when writing is allowed again
1. Row 1: one small change in the framework.
2. Build, then run the laws of rows 2, 3, 6 first: the merge is large and only a build shows whether presence is enough.
