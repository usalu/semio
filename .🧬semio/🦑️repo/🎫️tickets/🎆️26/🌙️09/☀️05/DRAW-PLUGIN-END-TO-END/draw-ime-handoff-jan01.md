# Draw IME text handoff

The delayed canvas textarea keeps focus when the editor arrives during composition. It holds a callback for the exact published edit and hands over the text on a subsequent non-composition input. Preedit input and `compositionend` alone leave the original field in control. When a platform gives no later input, the localized Continue in editor control offers an explicit handoff. Its announcement is available to screen readers.

The source is kept if the destination disappears, is replaced, or refuses the committed fragment under its byte allowance. A pending transfer retains the focus and destination checks used by delayed editor arrival. It does not erase the provisional field based on a timer. The editor uses its current revision and limit when accepting the transfer and reports the caret position of the inserted text for a live editor.

The mounted regression fixture covers late final input, final input before composition end, editor removal, editor replacement and refusal. The isolated React/JSDOM runner mounts the current production hook and overlay with the real renderer-neutral session and substitutes unrelated shell dependencies. It failed on the baseline focus change and passed all five current cases. The prior Escape check passed. The full application component suite, OS IME validation and signed browser release acceptance remain pending.

Other changes in this batch are [zero-net held nudge undo behavior](./zero-net-held-nudge.md) and [SVG CSS-wide paint keywords](./svg-css-wide.md). The SVG TypeScript suite passed 114 tests.

The [normal React import failure](./react-icon-texture-import-blocker.md) was reproduced independently. Both texture modules still were missing on recheck. Repository blocker `g1-m10-1147` is accepted at P1. The native and Vite producer handles are live and waiting on host capacity. Pages still advertises the previous preview.
