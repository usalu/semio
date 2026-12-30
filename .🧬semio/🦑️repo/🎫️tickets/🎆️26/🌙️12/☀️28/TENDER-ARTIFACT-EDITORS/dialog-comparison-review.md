# Dialog and comparison review

Static review only; no browser or builds were run.

## Removing the last bid bypasses the comparison protection

In the Bids view, import one bid, mark it preferred, and click its Remove bid control. `app.ts:3156` immediately splices the only bid and clears `activeComparison`; the following render removes the unload guard because `bids.length` is zero. No confirmation, save opportunity, or undo remains, so the preference and in-memory comparison are lost. This route bypasses `mayDiscardComparison`, although Clear view protects the same single-bid state. Guard removal of the final bid when the comparison is unsaved, or retain an undoable copy, and test the single-bid and selected-bid cases.

No additional concrete keyboard defect was established by static inspection of the new protection dialog. Existing tests use pointer clicks for its controls; keyboard Tab, Enter, Escape, and focus restoration to the invoking control remain unverified.

## Follow-up

Chrome confirmed that removing the last unsaved bid now offers the same choices as clearing the comparison and that cancel preserves the preferred price. Removing one preferred bid from a longer unsaved comparison prompts specifically about that bid. The browser test checks keyboard focus on Cancel, Tab to Save, Escape back to the invoking control, and cancellation with Enter after reopening.
