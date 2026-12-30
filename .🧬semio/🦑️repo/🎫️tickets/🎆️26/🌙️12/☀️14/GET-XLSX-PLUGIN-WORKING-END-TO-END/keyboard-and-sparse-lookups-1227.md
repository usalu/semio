# Worksheet keyboard selection and lookup work

## Keyboard

The React worksheet TableView now routes focus and selection through the same cell movement operation for ordinary navigation and Ctrl/Meta navigation. Ctrl/Meta+Home goes to the first cell. Ctrl/Meta+End goes to the end of the logical grid. Shift extends from the starting cell. If the destination is outside the materialized slice, selection waits for the destination record and uses its actual cell ID. IME composition and modified keys in an active text draft stay with the input.

The six added React tests failed before the change and passed afterward, with 20 total passing cases. They cover control and meta modifiers, range selection, the arrival of an offscreen destination and preserving active draft and composition input. They use Testing Library for keyboard and focus assertions and the shared JSON fixture for intent targets. The current arrows step to an adjacent cell, and End uses the authored grid extent, which in XLSX includes spare rows and columns. Excel-style jumps to the data edge and last used cell remain open. The WGPU renderer has its own routing and did not receive this change. See [the renderer audit](cells-focus-selection-1227.md).

## Formula lookup

MATCH, VLOOKUP, HLOOKUP, LOOKUP, XMATCH and XLOOKUP use the same sparse ordered cell source. A linear lookup consumes entries directly in the requested direction and stops on a hit. It no longer precollects every offset or looks up each cell's key again after the iterator yields it. Wildcards are compiled once per formula lookup using the shared criteria matcher. Plain ASCII comparison borrows its strings. Sorted binary search still materializes its mixed-value filtered sequence.

LibreOffice agreed with all 13 results in the neutral workbook fixture. An isolated Rust probe compiled the actual lookup, matching, comparison and ordered cell iterator implementations against a minimal calculation host. Its 15 cases passed. First-match and last-match probes each visited one cell from a 100,000-cell range with zero heap allocations inside the lookup. These are isolated function checks rather than an application load measurement. The real Cargo calculation law is pending.

## Release

The release remained alive in host capacity admission at its 7,161-second poll. The fleet generation view did not return a generation. The host still reported 14 grants and no detected deadlocks or idle grants, and the large Cargo grant had a live compiler preparation child. Latest local headroom was negative. No updated browser build was promoted to the Pages checkout.

The [viewer report](viewer-presentation-1227.md) covers the bounded multi-series line preview and its independent verification. Pane work established an independently checked axis model and worksheet frozen-count reader. Visible freezing still needs both renderers to consume the multi-band contract.

The requested Darwin fleet build reached worker selection with a replica cut, but g1-m16 had no ready checkout. A separate attempt exited because there was no current replica cut. A short observation is active and only submits another fleet request when it sees a recent cut. The original local release and descriptor requests are still running. See [pane projection evidence](frozen-viewport-projection.md).
