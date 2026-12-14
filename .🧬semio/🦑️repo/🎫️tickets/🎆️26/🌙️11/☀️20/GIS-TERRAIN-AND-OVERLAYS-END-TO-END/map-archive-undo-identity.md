# Map Archive Undo Identity

The imported history projection exposes a bounded action tail, so an Add Feature entry can fall outside it even when the archive retained the edit. The import wait now requires Undo availability and the focused imported editor; it no longer requires that entry in the tail.

Before Add, the acceptance captures the last existing position ID using the same scoped Artifact row reader that handles virtualized rows. After import it checks the exact appended ID, label and coordinates, then Undo must produce the prior count and, when nonzero, the same prior last-row ID. Zero remaining positions is the witness when the original count was zero. Redo must restore the exact appended position. Canvas ownership is checked around each operation.

The focused Node tests first failed on both the full eight-action tail success case and an unrelated Undo case at the old Add Feature assertion. After the change all eight tests passed, including unrelated Undo with a decreased count, zero positions after Undo, wrong imported coordinates, focus changes, and virtualized row materialization. No browser end-to-end run was performed for this focused change.
