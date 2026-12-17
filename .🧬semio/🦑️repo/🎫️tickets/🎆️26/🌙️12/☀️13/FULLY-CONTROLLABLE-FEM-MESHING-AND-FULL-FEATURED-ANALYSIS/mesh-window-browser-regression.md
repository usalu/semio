# Mesh Window Browser Regression

`fem-mesh-window-smoke.ts` exercises the 2D and 3D mounted Settings mesh panel using the matrix browser harness. It creates 32 distinct point overrides through the visible add control, requires a bounded initial tree window, scrolls to a row outside it, edits its X coordinate, reopens Settings, removes it, and uses Undo to recover the same stable row and value. It checks the harness fatal console and stall indicators.

`node --check` passed. The browser test has not run against a build containing the windowed panel; ports 6167 and 6168 predate that implementation. The add loop and actual DOM tree/scroll selectors must be confirmed on the next fresh build. Bun was unavailable on PATH; no native or WASM build was started.
