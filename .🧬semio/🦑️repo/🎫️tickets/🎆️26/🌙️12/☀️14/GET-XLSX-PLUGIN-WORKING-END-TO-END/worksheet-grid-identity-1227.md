# Worksheet grid identity and browser cell lookup

The editor and viewer now key each worksheet grid by its workbook relationship ID. Row keys derive from that same grid identity. Find and Go To Cell use the editor's grid key when they publish a reveal. Moving a tab therefore keeps its grid identity and releases the previous grid's pending navigation once another worksheet replaces it. Relationship IDs containing percent signs or the tree-window separator are escaped before they enter the key.

The browser table also resolves ordinary keyboard targets directly in the current row and column slices. It no longer allocates a coordinate object for every materialized cell on each slice update. Rectangular picks still gather their candidate cells and preserve the existing range behavior.

An independent openpyxl check reopened the worksheet reorder fixture with its relationship assignments and cell contents intact. The isolated Rust source probe passed eight grid identity cases and verified the new Find/Go To reveal key. Twelve existing viewer workbook fixtures were checked for their first-sheet relationship IDs. The 24 focused React cases passed after direct lookup was added, including a jump from scrolling cells to a frozen origin and a pending jump to an offscreen cell. Full native app compilation and mounted WGPU validation remain pending.

The [steady-state audit](viewport-steady-state-1227.md) identifies full worksheet preparation and array validation that still recur during viewport changes. The shared retained owner needed to eliminate those scans is outstanding. The [viewer report](viewer-presentation-1227.md) tracks chart cache work, and the [frozen viewport report](frozen-viewport-projection.md) tracks the remaining native geometry and hit testing.

## Release

The local release remains queued in host capacity admission. A new replica cut allowed another worker-verified Cargo build to be requested. The launcher received its initial 256 MB grant after 70 seconds and is now waiting to grow it to 2,048 MB for implementation promotion. Worker placement has not started. No new bundle has reached the Pages checkout.
