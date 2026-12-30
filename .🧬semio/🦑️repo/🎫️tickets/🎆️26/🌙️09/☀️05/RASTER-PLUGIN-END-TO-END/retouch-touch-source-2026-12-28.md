# Touch source for Clone and Heal

The Paint2d editing overlay now exposes an English/German “Choose source point” toggle for Clone Stamp and Healing Brush, with pressed state, visible status and Escape cancellation. A touch or pointer chooses the source on release; the next stroke uses the existing retouch source and dispatch. The existing Alt-click and keyboard S paths remain. The no-source notice now mentions the visible control.

The armed choice is bound to the active layer, tool, target and utility generation. Tool/layer changes and stale generations retire it. A pointer cancellation, lost capture, blur or a second touch discards only the tentative point and leaves the choice ready for retry; Escape or another button click cancels the choice. Neither choosing nor cancelling the source sends a retouch command. No source is assigned during a pinch.

Mounted touch cases use the shared language-neutral gesture fixture and verify the resulting clone/heal offsets against gl-matrix, plus cancellation, refusal, retry, pinch, stale generation and tool replacement. The initial focused mounted red (20261228T181830382Z-73351-l1u673) used a temporary ticket-only in-memory isolation of an unrelated concurrent Scrollable duplicate; sprchunk then repaired that file. Final unmodified shared collection passed 10/10 including existing Alt-click, S and no-source cases (20261228T182222255Z-79813-dkv7pu). A separately exposed blur gap was reproduced before its fix (20261228T182032362Z-76521-vedtl1). Browser touch-device and packed acceptance were not run.

Production: Paint2dHost/✍️editing/🟦️.tsx. Tests and fixture: editing/🧪️tests/🖱️selection-focus/🟦️.tsx and editing/🧪️tests/🧫️fixtures/🖌️tool-gestures/🔣️.json. B is untouched.
