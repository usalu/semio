# Embedded editor geometry

## Reproduction

The initial prompt limit followed the browser viewport. A 164 × 120 editor in a 1280 × 900 viewport could put its value field under the top controls. After limiting the prompt separately, opening Actions overlapped the field by 26 pixels. Opening Utilities overlapped the tool area by 232, 132 and 72 pixels at the three compact sizes.

## Browser changes and checks

The window's resize observer now measures the tool input and the chip rows in its own editor. I limited the interaction area to half the editor where the field fits, leaving the field visible while the prompt scrolls. A rail sharing its column lifts the tool area and consumes only the remaining height. Upper panes reserve space for the tool area only in columns that intersect it.

The JSON cases and Chromium test exercise three full viewport sizes, five embedded resizes including returning to the smallest size, and both panels at 320 × 280, 210 × 180 and 164 × 120. The embedded host has a nonzero offset. The cases check one divider across the prompt and field, zero separation at the adjoining panels, prompt scrolling, keyboard focus and the last of 34 controls remaining visible. They verify that scrolling leaves the input in place. The browser test uses a running tool with a German instruction and verifies one submission.

The four panel and feedback suites passed 45 tests. The broader renderer run passed 964 tests in 48 files. The two sets overlap. TypeScript found zero errors in 1,255 selected sources from an 8,271-file program.

## Native geometry

The native view imported a missing window interaction rectangle. The window action package now places the field above the bottom controls using the existing bottom-middle anchor and clamps the height to leave space for Actions. Actions stop at the input where their columns intersect. The native suite reads the compact sizes from the same fixture as Chromium. The [isolated geometry harness](panel-edges.py) compiled and passed those placements and 6,144 open anchor cases with the production geometry functions and minimal layout types. Tree-sitter parsed 12 Rust files.

## Remaining work

The [native navigation](native-navigation.md) Cargo job remained queued at 1,003 seconds, with a single-job memory reservation of 3,479 MB. No linked native test result is claimed. The standalone harness does not run retained drawing, pointer routing, scrolling or native keyboard interaction. The horizontal native Utilities renderer advances each item by its full width and requires a separate overflow and hit-testing check on narrow windows. Other platforms and the complete plugin matrix remain unverified.
