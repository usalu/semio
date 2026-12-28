# 🧾️ Step C: settling long jobs, contract version 3 (requirements, 2026-12-23)

Owner: session "Draw: colour, export, view". Starts after step B (store repairs, agent aae0e2f3a9f80a185). Nothing here is written as code. Contract version 2 and the draft are in `🔀️plan-import-rebase.md`, the findings in `🔎️review-store-settling.md`, the split in `🏁️after-clean-libraries.md`.

**Until this step is applied, every edit still cancels a running import and restarts other long jobs.**

## Decided by the main session

1. **Edits never cancel an import.** Only closing the document, losing write permission or the user's cancel ends it. Target group gone or locked: root. Position clamped. Equal assets not added twice.
2. **A short hold is allowed** instead of taking a prepared batch back, if the comparison shows that it is simpler and safer:
   - a fixed bound in turns, independent of the size of the job;
   - only the short commit of an already prepared result falls into it; a large result is prepared before the hold;
   - local gestures keep moving on screen while their commit waits;
   - remote edits are queued, not refused;
   - it ends on commit, cancel, close and error.
3. **State slot per publication:** empty at the start, filled by `publication_source_changed`, or by `rebase_publication` itself for imports, which have no comparison phase; readable in `rebase_publication`; dropped with the publication; counted in the memory accounting; discarded when `current` changes.
4. **`rebase_publication` with a cursor** over several turns; the revision check at the commit covers the time in between.
5. **One id index** for imports, region jobs and the operations of draw-paths-tools: the sorted index of agent a048ca7313a2124d7, kept in the slot.
6. **Redo (finding 9):** an import (`Additions`) keeps the redo list, because it was started before the undo and only adds layers. Undo follows the time of landing, so the next undo removes the import. A redo afterwards is checked as usual and refused with a notice if it no longer fits. Every other edit empties the list as today, and only a real commit does so.

7. **Shared pages come first:** before schema batch 1 the document's layers move to shared pages (`🏔️large-drawings.md`, "Document copies", agent afadb27e96d331104). Then a second document no longer costs a full copy, and equality may skip shared pages; the limits of the comparison are checked again after that.
8. During preparation the staged document moves from `stage.post` into the preparation. Whatever ends a prepared batch must retire it there.

9. **Written on top of step B:** the edits E1 to E11 of `🩹️step-b-store-repairs.md` go first. E8 and E9 change `advance_apply_batch_inner`, which the settling step touches too, so its anchors are taken from the code after step B. The draft in `🔀️plan-import-rebase.md` predates them.
10. **One queue:** agent aae0e2f3a9f80a185 plans that short local edits are queued, or repeated with the same operation id, instead of going stale. The hold uses that queue and brings none of its own.

11. **Undo of an import whose picture others use:** pictures are named by content, so a later import may share one. Undoing the first import must then leave the picture in the drawing: the inverse of `import-image-asset` becomes "remove if unused" instead of failing with "still used" (`🧱️structure/…/🗑️remove-image-asset`). Not step C itself, but step C makes it common. Owner: agent ade985947885aad60 of the main session, in progress; decided equally for all participants at replay.

## Findings to answer here

| Finding | Requirement |
| --- | --- |
| 2 | if a batch is ever taken back: `prepare_apply_batch_close` runs to its end over several turns |
| 5, the rule | "superseded" only before the first commit write; after it, only success or a fatal store fault; never a second application |
| 6 | no selection, presence or effect before the commit; one explicit flag gates all later lanes |
| 7 | a dependency other than `Strict` only without a streamed transaction |
| 8 | restarted comparisons count as rounds; the hold has one owner, covers every writer and is released at the commit, not at the acknowledgement; two long jobs both finish |
| 10 | the store clock never goes backwards; a changed count of applied edits leads to a new round, not to an error |

Findings 1, 3, 4 and today's part of 5 belong to step B. Until 4 is solved there, the rule holds for edits that had arrived at the commit; edits that arrive later but are ordered earlier are not checked.

## Fixtures beyond those in the draft

- draw, start import, undo, import lands, redo, undo twice
- two long jobs plus a remote edit in every turn: both finish within the stated bound
- cancel, close and an error during the hold: released in the same turn, queued remote edits applied in order
- a local gesture during the hold: visible at once, committed after it
- the tests named in findings 2, 5, 6, 7, 8 and 10
