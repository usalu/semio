# ResizeObserver attribution trace

`site/resize-observer-trace.ts` is an opt-in Playwright init script, installed by the release harness only when `RASTER_RESIZE_TRACE=1`. It wraps the native observer before app startup, retaining the latest 100 construction stacks, observation changes and delivered callback targets with dimensions. On a browser ResizeObserver loop error it logs the complete bounded ring as `[RESIZE-OBSERVER-TRACE]`; the callback immediately preceding the error is a lead rather than proof of ownership because multiple observers can contribute. The packed proof is never modified.

A jsdom fixture with an independent ResizeObserver double passed and verifies callback forwarding, target identity, and error logging. No browser was started; coordinate the focused QeeJ9p scenario after existing QA exits. The trace and harness change remain in the live ticket and have not been synchronized to the bundle.

## R7 Forty Layers

Run `20261228T040025451Z-35780-kvzxtc` passed in 41 seconds with a 1,172 MiB browser peak and reproduced the loop error. The last callback in two complete emitted snapshots was the navbar band observer, constructed at packed `chunk-J2bBXaA4.js:31091:476772`, mapping to `ui/🧱️elements/🔝️Navbar/🟦️.tsx:141–168`. It reads child and panel bounds and conditionally updates free-band layout. Mode-dock stack and utility/window-body observers also ran in the same frame immediately beforehand. The final close snapshot exceeded browser console serialization limits and was truncated, so the precise close-specific callback sequence is unavailable. These observations establish participation, not causation; no product fix was made.
