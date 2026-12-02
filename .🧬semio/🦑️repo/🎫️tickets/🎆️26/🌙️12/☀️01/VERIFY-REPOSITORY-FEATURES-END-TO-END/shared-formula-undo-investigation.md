# Shared Formula Undo Investigation

The strict and transitional browser journeys cleared and saved the shared-formula master, but the subsequent Undo wait timed out with A1 blank and no reported fault. The journey used `s.clickAction("undo")`; its helper returns silently when it cannot find an action, so this result alone does not establish that Undo was dispatched. A focused strict replay added an explicit availability assertion to distinguish an unavailable action from an ineffective history operation.

The natural-file save path persists and exports an archive; it does not explicitly dispatch `commitCheckpoint`. The reserved Undo route intentionally treats empty history as a successful no-op, so the prior lack of faults cannot distinguish an empty history from missing invocation.

A focused strict replay against the captured core established that `railHas("undo")` returned false after save, so the former helper did not dispatch Undo. The framework declares `mod+z` and `mod+shift+z` bindings for Undo and Redo. The journey now exercises these bindings with the input blurred before and after the save, distinguishing history behavior from save behavior without navigating shell chrome. The corrected replay is pending.

The strict replay after changing the journey reached both the cleared and restored downloads, demonstrating Undo and Redo before and after the first save. Its final save after the second Redo failed with `natural-file.archive-not-persisted`, which means verified folder readback failed; it does not mean the program failed to export an archive. A possible independent race was found in the folder actor: a nonempty read may finish after a newer own write and overwrite the actor’s held state. A deterministic actor test has been added; its focused run is waiting for capacity. Temporary diagnostics report persistence failure codes and readback match status without logging archive bytes. Causation for the browser failure remains unconfirmed.

The stale-read actor test failed before the guard: an old archive was emitted as `documentArchiveReplaced` after a newer own write. The actor now ignores a nonempty response if its held archive changed during the read, matching its existing empty-response guard. The focused green rerun is queued; browser causation remains unconfirmed.

The full folder worker suite passed 19/19 after the guard. Strict explicit shared-formula replay `x-txbu7r1p` subsequently passed open, edit, Undo/Redo, save, reopen, and independent archive checks. Another strict run failed reopening after a sentinel edit without an exposed cause; a broader replay remains in progress. Temporary product logging has been removed.

All four `x-txbu7r1p` browser logs subsequently reported PASS: explicit and implicit shared-formula masters under both Strict and Transitional profiles. Aggregate independent validations are owned by the parent run.
