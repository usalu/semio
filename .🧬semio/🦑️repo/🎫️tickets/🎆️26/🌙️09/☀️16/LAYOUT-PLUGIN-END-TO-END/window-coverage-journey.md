# Layout Window Coverage Journey

Set `SEMIO_LAYOUT_WINDOW_COVERAGE=1` when running `browser-react-journey.mjs` against the existing React Layout server. The optional stage checks owner-addressed Blueprint Select and Transform utilities and that Preview has no utility buttons or toggle. It sets both Page options to page-1 and uses the existing real app Add Frame command and document row identity checks; both canvases must repaint on creation, undo and redo, and return to their corresponding earlier pixels after undo and redo. The original journey remains runnable without this flag.

The script passed `PATH=/usr/local/bin:$PATH repo tools exec node -- --check <driver>`. No browser was started and no bundle was built. The Preview utility-toggle selector, canvas bounds, pixel thresholds and rendering timing require execution against the actual bundle. Changed pixels and reversal are tied to the exact document frame history but are not a frame-specific geometric or color oracle; canvas selection, animation or chrome effects could create false positives or residual differences.

## Application command focus across windows

The `editor-windows` journey now activates Preview through its real dock tab, verifies the published active window, and invokes Add Frame from the application palette. It invokes Undo from Blueprint and Redo from Preview, verifies stable document row IDs and checks the corresponding visual change in both canvases after each operation. Each comparison captures both canvases with the same active Blueprint window to isolate the repaint from the tab focus change. The non-window journey keeps its original navigation. Node syntax verification and the managed window/transfer plan passed. The browser build remains in progress.
