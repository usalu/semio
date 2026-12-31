# Window control layout audit

The scan covered application plugin editor source and reusable window components, excluding test files and generated directories. No nonzero `SpaceToken` gap appeared in the plugin editor scan. Two padding uses in Remodel apply to empty-state content rather than separate adjacent controls. A general absence of these two gap spellings does not establish that every layout is correct.

## Utility rail changes below a stable parent

[`Window/🟦️.tsx`](../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx) computes the top-panel reserve from `utility.scrollHeight` in `observeWindowPanes`. The observer subscribes only to utility children present on the effect run. The effect dependencies contain the `utilityBar` React element but do not cover a mounted child changing its own state. If the rail is already limited by `maxHeight`, adding or replacing descendants can change `scrollHeight` without changing the utility border box or resizing any previously observed child. The top panes can then retain the old reserve. Dynamic children introduced later are also never observed.

Reproduce in Chromium with a `Window` whose fixed `utilityBar` element owns internal state, a top pane, and a constrained window height. Make the internal child add enough rows to exceed the already capped utility body. Verify that `--window-utility-reserve`, upper-pane bottom edge, and utility body top are recalculated, then remove rows and check the reverse. Observe relevant child-list mutations and maintain the set of resize-observed descendants. Filter unrelated DOM mutations and clean up observers when the window unmounts.

## Prompt values can become unreachable in the desktop band

`WindowToolPrompt` places all value buttons in one wide-screen flex line. Each value button is `shrink-0`, while the containing prompt uses `@lg:overflow-hidden`. There is no horizontal scroller or fold mechanism in that line. With several active text-valued options or sufficiently long translated values, the buttons can extend beyond the clipped area. The existing tool-prompt test checks that one value retains `shrink-0` and that the full string remains in `title`, but neither assertion checks reachability. Keyboard focus can therefore reach an off-screen button while the user cannot see or click it.

Reproduce with Chromium at just above the container-query threshold, with three long German value options. Check each button rectangle against the prompt's visible bounds and use keyboard traversal and pointer clicks. Retain the fixed-height desktop band while exposing overflow through an accessible, focusable scroller or an explicitly foldable region. The existing title can remain as extra information but does not make hidden buttons operable.

Chromium mounted the real prompt with three German values at a 510 px container. It remained in its narrow wrapping mode, and all three buttons were within the prompt. The wide-mode clipping scenario therefore remains unverified. The read-only probe is [audit-tool-prompt.cjs](audit-tool-prompt.cjs).

## Additional source inspection

The sample offer and flow catalogue both constrain an outer floating pane with `overflow-hidden` while placing a scroller inside. Both structures explicitly provide a scrolling child, so source inspection alone does not establish a seam or reachability violation. The utility reserve and desktop prompt scenarios above remain candidates rather than rendered failures. A scan of renderer TSX found no additional adjacent button groups using numeric gap classes.

## Oversized desktop prompt value

Chromium confirmed that the current desktop scroller handles the original six German values at 528, 640, and 1024 px. A single much longer German value exposed a remaining issue: its 925 px button exceeded the 344 px prompt viewport at 528 px, making it impossible to bring the entire focused control into view. The window prompt now measures its own width with a ResizeObserver, caps value controls to that width, and preserves the full value as the button’s accessible name and title. The real Chromium regression in `Window/🧪️tests/🪜️tool-prompt/geometry.cjs` uses the portable `tool-values.json` fixture, traverses and clicks every control, checks shared seams and accessible names, and verifies resizing down again. It passes at 320, 528, 640, 1024, and 528 px. A direct unconfigured Vitest invocation found no files because this repository uses nonstandard test names; it did not run the component suite.

## Real utility reserve verification

`utility-real-window.cjs` mounts the real Window, engagement pane and stable utility child in Chromium. Its internally managed utility rows change 4 → 12 → 24 → 5 → 4, including growth while already capped and shrink below the cap. At 1024 px width and 300 px height, reserves were 120 → 150 → 150 → 144 → 120 px; the upper pane bottom and rail top met within 0.5 px at each step. At 320 px the upper pane is folded and did not overlap the utility rail; the same reserve sequence was observed. In both widths, Tab traversed from the first to last utility button, with the final focused control visible inside the rail at every step. The Chromium probe passed. The previously suspected missed mutation is not reproduced in the current implementation; no component change was needed.

## Rich window cap recheck at 768 px

`rich-window-recheck.cjs` mounts the current Mode and two rich windows with the same pane inputs as `window-rich-many`, using the current default two-window layout. Chromium at 768 × 1024 measured windows [0,384] and [384,768]. In the first window Search occupies x=[180,204] and Window Options x=[360,384], both y=[28.7656,52.7656]; in the second they occupy x=[564,588] and x=[744,768]. Each pair therefore has 156 px between its controls in this standalone current-component harness. Search belongs to `window-search-zone` at `top-middle`; Options belongs to `window-measures-stack` at `top-right`. They are distinct anchored pane groups with independent named buttons, rather than adjacent cells of one row. The open interval contains window canvas and portions of other pane outlines, not an absent common edge between two adjacent controls. No geometry change was made.

The archived `round3-os-live.tsx` sets the old `kind: row` layout and its `kind: window` nodes use `id`; the current layout contract uses `kind: split`/`windowId`, and this old layout renders an empty Mode when used as written. The current two-window layout reproduces the intended 384 px windows, but the standalone harness does not establish that the earlier 39.79 px measurement was identical or directly comparable.
