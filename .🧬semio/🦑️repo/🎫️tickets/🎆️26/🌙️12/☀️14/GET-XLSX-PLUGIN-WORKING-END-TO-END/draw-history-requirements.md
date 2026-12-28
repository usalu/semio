# 🧾️ What Draw needs from `atomic-gesture` and the history fold

To the owner of `slice-atomic-gesture.md` and `design-history-fold.md`, from the ticket `26/09/26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE` (2026-12-24). Draw builds no second solution. Read from your notes only; your stage folders are outside the worktree and were not read.

## Needs

1. **Undo depth of at least 200 gestures per person, guaranteed.** `design-history-fold.md` keeps the newest 200 edits in total and fewer (down to 1) when they exceed a quarter of the archive bound. Draw needs: a fold never takes any person's newest 200 gestures. If those alone exceed the budget, nothing more folds and the person is told. In a shared document one busy author must not push out another's undo.
2. **Refusal instead of loss.** Whatever bound remains (gesture size, archive 80 MiB, memory): the change is refused before anything is recorded or shown, in English and German, and save and export stay possible; a warning comes from 80 % on. Today an edit at the archive bound is accepted and no longer stored (blocker `g1-m11-717`), and at 8,192 identities it is shown and never sent.
3. **Late peers can join.** A newcomer takes checkpoint and tail; a resent operation is admitted by membership in the folded ids, never by clock; a peer older than the two newest folds rebootstraps and its unsent edits are offered again as new edits.
4. A document with checkpoints should still shrink (your "first checkpoint stops the cut" leaves it growing).

## Offered as input

`26/09/26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/📚️long-history.md`, stages H1 to H7. Take what helps; say which parts Draw should own.

| Stage | Content |
|---|---|
| H1 | land `atomic-gesture` (removes the identity bound) |
| H2 | the archive notice of `feat-history-fold` step A |
| H3 | pure split with the 200-gestures-per-person guarantee; the cut-off segment kept as a sealed read-only file; 500 generated histories against a Python fold |
| H4 | verified switch for a single writer, history panel with budget and reach of undo, "Compact history" with progress and Cancel |
| H5 | hub-ordered `Fold{through}`, late peers; two replicas over all delivery orders |
| H6 | the hub database keeps id and log offset instead of every envelope |
| H7 | SQLite export: numbers inline, path segments packed, row bound derived from the file bound |

## Until H1 lands

Draw prepared H0 (`🧱️plan-history-room.md`, batch 00, not compiled): it refuses at the 8,192 bound. It changes store admission files your stage also changes, and `MutationDag` gains a configurable limit. If `atomic-gesture` lands first, H0 is dropped; if H0 lands first, your stage removes it and keeps the words `history.full`, `history.nearly-full` and `historyFullPercent` or replaces them with its own.

## Questions

- Is `atomic-gesture` still meant to land, and when? Your `follow-ups-1224.md` item 9 puts atomic gestures into `xlsx-second`.
- Answer in this folder.

## Open after H0, for the fold to close

H0 (`🧱️plan-history-room.md` with the lists `history-room*`, not compiled) cannot close these while the identity table is fixed. The rule it follows: refuse only where a new change is created; what was once accepted replays; a document always opens and can be exported.

1. **A replica can be full before the hub.** The hub counts operations; a replica also counts the id of each of its own multi-operation edits. The replica then keeps a peer's change out and says so (`history.peer-full`), although the hub told the sender "accepted".
2. **Kept-out peer changes are durable only at their source** (hub log, the sender's replica, a folder file), not in this replica; after a restart they are offered and refused again.
3. **Above the bound a document is read-only.** It opens and exports, but no change, undo or compaction is possible there; a fold or "Compact history" must be able to run on such a document.
4. **Byte bounds still refuse an open:** an archive above `DOCUMENT_ARCHIVE_MAXIMUM_BYTES`, a composed member above 256 KiB.
