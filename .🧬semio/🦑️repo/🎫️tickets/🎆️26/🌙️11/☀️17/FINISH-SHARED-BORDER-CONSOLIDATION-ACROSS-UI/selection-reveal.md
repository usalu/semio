# Editor selection, scrolling and shared cell borders

## What changed

- Each selection domain now uses the last ID as its active item. A malformed final ID or a final ID addressed to another window cannot revive an earlier cell. The shared fixture also covers UTF-8 byte lengths and a leading U+FEFF in a table key. Native rows and columns are kept per table within a surface. A sibling projection no longer displaces the prior one. Retired row projections and closed windows are pruned. Tables that only stream columns do not depend on a row measurement.
- When a folded web table becomes measurable, it reveals its pending selection once. Changing selection cancels the previous observer, including a queued callback. The reveal neither takes focus nor emits another intent.
- Frozen columns and scroll padding use the inline start edge. Keyboard movement and passive reveal share the same scrolling implementation. The web observer converts negative right-to-left scroll offsets to logical offsets when requesting streamed columns. Native editable cells use the router's mirrored arrow mapping.
- Uncommitted text, nonempty text selections and IME composition keep ownership of navigation. Clean fields support document jumps. Plain text cells retain their label padding. Cells hosting controls stretch their children to the available space. The interpreter and control port share the direct cell ID so text controls can use the enclosing border system without an inset frame.
- The ticket's controls browser check now reads the actual shared wrapping rules with PostCSS. Its previous regex assumed a superseded flex shorthand.

## Evidence

- Reproduced the folded-window failure and a stale callback scrolling to an old selection. The new direction test initially failed in RTL. Four input ownership cases and the editable-frame case also failed before the respective fixes.
- Vitest passed 338 tests across five files. It reported existing React act environment and multiple Three.js instance warnings. The DOM suite passed 34 tests with 160 assertions across six files. The focused table check passed six layout cases and fourteen embedded input cases.
- Chromium checked 24 combinations of direction, scale and column movement. The browser's own nearest-edge scroll was the independent oracle. The measured gap at the frozen boundary was zero, and every served range included its target. The ticket harness grid-flow.cjs reads the live TypeScript functions and uses a small browser grid. This is separate from application-level rendering.
- The existing browser table group checks passed. The narrow controls harness found six zero gaps and no overflow in each input mode, with 24 px desktop and 44 px touch heights. English desktop and German touch keyboard formatting checks both passed.
- Four modified Rust sources passed syntax parsing. The native tests were added but have not run. The host continued reporting negative capacity headroom during this pass. The previous native build attempts and capacity report are recorded in native-grid.md.
- The selected TypeScript check covered 1,126 sources in a 7,862-file program. The eight unresolved generated declaration errors remain in utilityGroups and repeatMerges. No generated declarations were edited.

## Limits

The direct cell check uses actual interpreter inputs and asserts the frame ownership in the DOM. Full application painting, native compilation, multiple simultaneous domains in a running native shell, and Windows, Linux and devcontainer verification remain open. The repository-wide objective also requires a broader audit of command, tool, utility and action ownership across all applications.
