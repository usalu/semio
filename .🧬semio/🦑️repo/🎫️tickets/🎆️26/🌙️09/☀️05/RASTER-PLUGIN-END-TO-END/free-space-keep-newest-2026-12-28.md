# "Free up space" keeping the newest undo steps: what the store needs

Today `🏪️store/🧹️free-space` (in `second`, not compiled) builds a new envelope from the current document: every undo step goes. Keeping the newest N instead needs:

1. **The state at the cut.** Materialize the document as it was before the N-th newest edit; it becomes the new genesis. Checkpoint preview does this for checkpoints only; it is needed for any edit.
2. **A re-rooted log.** Keep the N edits with their ids, inverses and order; rewrite the causal parents of the first kept one to the new genesis. Keep the redo stack.
3. **References below the cut.** `applied_edit_ids`, checkpoints (`change_ids`, `parent_id`, current checkpoint) and composition pins may name dropped edits or commits: drop unpinned ones, and never cut below a commit a parent document pins.
4. **Size per step.** Encoded bytes of each edit and its inverse, so N can be chosen for a wanted amount and the question can state it truthfully.
5. **Other holders.** A peer or backbone with an older frontier cannot merge into a re-rooted log. Allow it only for a local document, or start a new document epoch that peers reload.
6. **Atomic swap.** As today: an interruption leaves the old or the new document.

Law: after cutting to N, the current state and each of the N undo and redo states equal those before the cut, byte for byte; undo N+1 is refused; the archive is smaller.

Build order: 1, 2, 4, the law; then 3 and 5; the dialog last.
