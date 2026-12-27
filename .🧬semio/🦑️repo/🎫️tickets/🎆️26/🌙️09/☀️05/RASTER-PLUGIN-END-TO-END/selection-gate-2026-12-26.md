# Raster selection release gate, 2026-12-26

Added a fresh-page Chromium scenario to the site release runner. It imports the 128×128 fixture, selects its centre 9×7 rectangle using Marquee Select and keyboard input, deletes it, then checks the exact Sharp-decoded PNG bytes after Delete, Undo and Redo. The expected clear changes only the chosen rectangle in the 512×512 composite.

A light Bun check imported the module and transpiled the runner; its expected buffer matched an independently composed Sharp `dest-out` oracle. The candidate browser scenario was not run: runtime selection settlement, exact dimensions and pixels remain acceptance assertions rather than observed results.
