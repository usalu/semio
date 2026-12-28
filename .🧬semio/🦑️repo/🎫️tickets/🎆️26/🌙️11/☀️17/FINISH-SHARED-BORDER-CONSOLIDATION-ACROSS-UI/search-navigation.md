# Window search and keyboard navigation

## Behavior

Window search uses the suggestion ID and current draft to track a choice. The input announces the selected option, the command list highlights it, and confirmation resolves the same item after a reorder. The popup exposes a listbox and an empty-result status. Alt plus Down opens the list and Alt plus Up closes it. During composition, the input leaves navigation to the input method. Starting or ending a tool retires the idle draft.

The command list scrolls its own viewport just enough to expose the active item. The Chromium case measures the lower edge of the search row and the upper edge of its popup at a 360 × 480 viewport. It checks a zero pixel gap, wraps to the last of 34 actions, verifies the active descendant and visible row, and checks the dispatched result. The expected display name follows the existing compact action naming convention.

The shared Panel source referenced a missing keyboard helper. Its implementation records the keyboard opener per shell and anchor, focuses search on keyboard opening, and leaves pointer opening alone. Escape gives editors, popups and populated search fields the first opportunity to handle the key. Dismissing from an empty search returns focus to the keyboard trigger when it remains mounted.

## Verification

- Five new window search cases failed before the selection change. The two Panel cases also reproduced premature dismissal when the search field contained text. All 27 tests across the three focused suites passed using the navigation and panel opening JSON fixtures, Vitest, React Testing Library and jsdom.
- All 45 tests in the four panel and feedback suites passed, including the Chromium case. This set overlaps the broader editor tests.
- The final editor run passed 961 tests in 48 files. It logged multiple Three.js instances and an unavailable paint editor during a refresh test. TypeScript found no errors in the 1,253 selected sources of an 8,253-file program.
- See [native search and geometry](native-search.md) for native coverage and build limits.

## Remaining checks

A browser measurement at one phone-sized viewport does not establish uniform geometry in every editor or screen size. The focus helper was tested with an isolated React panel and the real popup was tested in Chromium. A live assistive technology session, a linked native build and the complete platform matrix remain outstanding.
