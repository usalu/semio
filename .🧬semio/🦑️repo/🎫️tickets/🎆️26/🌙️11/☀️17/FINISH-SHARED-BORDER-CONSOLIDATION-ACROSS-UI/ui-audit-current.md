# Window control layout audit

The scan covered application plugin editor source and reusable window components, excluding test files and generated directories. No nonzero `SpaceToken` gap appeared in the plugin editor scan. Two padding uses in Remodel apply to empty-state content rather than separate adjacent controls. A general absence of these two gap spellings does not establish that every layout is correct.

## Utility rail changes below a stable parent

[`Window/🟦️.tsx`](../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx) computes the top-panel reserve from `utility.scrollHeight` in `observeWindowPanes`. The observer subscribes only to utility children present on the effect run. The effect dependencies contain the `utilityBar` React element but do not cover a mounted child changing its own state. If the rail is already limited by `maxHeight`, adding or replacing descendants can change `scrollHeight` without changing the utility border box or resizing any previously observed child. The top panes can then retain the old reserve. Dynamic children introduced later are also never observed.

Reproduce in Chromium with a `Window` whose fixed `utilityBar` element owns internal state, a top pane, and a constrained window height. Make the internal child add enough rows to exceed the already capped utility body. Verify that `--window-utility-reserve`, upper-pane bottom edge, and utility body top are recalculated, then remove rows and check the reverse. Observe relevant child-list mutations and maintain the set of resize-observed descendants. Filter unrelated DOM mutations and clean up observers when the window unmounts.

## Prompt values can become unreachable in the desktop band

`WindowToolPrompt` places all value buttons in one wide-screen flex line. Each value button is `shrink-0`, while the containing prompt uses `@lg:overflow-hidden`. There is no horizontal scroller or fold mechanism in that line. With several active text-valued options or sufficiently long translated values, the buttons can extend beyond the clipped area. The existing tool-prompt test checks that one value retains `shrink-0` and that the full string remains in `title`, but neither assertion checks reachability. Keyboard focus can therefore reach an off-screen button while the user cannot see or click it.

Reproduce with Chromium at just above the container-query threshold, with three long German value options. Check each button rectangle against the prompt's visible bounds and use keyboard traversal and pointer clicks. Retain the fixed-height desktop band while exposing overflow through an accessible, focusable scroller or an explicitly foldable region. The existing title can remain as extra information but does not make hidden buttons operable.

Chromium mounted the real prompt with three German values at a 510 px container. It remained in its narrow wrapping mode, and all three buttons were within the prompt. The wide-mode clipping scenario therefore remains unverified. The read-only probe is [audit-tool-prompt.cjs](audit-tool-prompt.cjs).
