# Selection Cancellation Exact Browser Fixture

The existing Tasks cancellation scenario in `raster-react-tool-gestures.ts` checks a formerly empty selection via contour absence and verifies an asset key. This fixture starts with a 7×5 marquee, invokes Wand, requires the native operation task to appear, and cancels through the Tasks button. It verifies the complete exported RGBA after cancellation, then uses a Bucket action to prove the prior selection survived by checking every exported pixel against the independently constructed 7×5 expected image. Undo and redo must reproduce both complete images exactly. It requires the public task to actually appear, so a too-fast operation fails rather than claiming cancellation.

Run from the repository root with the exclusive headed-browser slot:

```sh
RASTER_BROWSER_HEADED=1 repo capacity run --memory=2048 -- repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/selection-cancel-exact-browser.ts' http://127.0.0.1:6186
```

The fixture wraps the existing ticket workflow in memory, without changing application code. `--check` verified its unique workflow anchor and transformed TypeScript syntax in run 20261213T160459371Z-876-rl7c37. No browser was started and no live behavior is claimed. If the task finishes before it can be observed on the optimized build, this fixture cannot establish an admitted cancellation and must be adapted to a larger naturally slow input rather than silently accepting completion.

## Actual optimized React result

Headed run `20261213T160600691Z-1540-3s2du8` on 6186 exited 0 with one 1,280 MB browser slot. It cancelled native operation `operation:22` in Tasks, after a committed marquee. The complete PNG after cancel exactly matched the original. The next Bucket changed exactly the 7 × 5 marquee, with exact Undo and Redo verified by independent Sharp decoding. The 59.94 seconds is the whole workflow, including boot/import and four exports.
