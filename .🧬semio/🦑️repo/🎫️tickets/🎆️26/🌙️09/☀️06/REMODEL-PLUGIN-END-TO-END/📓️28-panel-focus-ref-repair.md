# Panel keyboard focus binding

The panel supplied no `panel` ref to `usePanelKeyboardOpenV1`, causing the strict TS2345 and runtime exceptions when focus or Escape reached `panel.current`. The panel now passes its existing rendered root ref; the hook returns void, so the obsolete `onKeyDown` assignment was removed. Its document-level escape surface handles the panel including its chrome-hosted layout.

The existing focused keyboard suites initially failed two panel focus tests with `panel.current` undefined. After the repair both suites pass: 51 tests.
