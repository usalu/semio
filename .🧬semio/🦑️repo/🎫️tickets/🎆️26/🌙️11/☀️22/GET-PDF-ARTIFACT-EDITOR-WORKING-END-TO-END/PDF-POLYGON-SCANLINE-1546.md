# General polygon scanline prototype

The mounted non-rectangle mask allocates a floating-point sample for every pixel plus a crossing buffer for every sampled subrow. The ticket-only alternative stores indexed active edges and computes at most one row's four ordered span lists at a time. It preserves the exact current winding and partial horizontal coverage order.

Six language-neutral curves/polygon arrangements and both even-odd and nonzero winding passed bit-for-bit against the actual extracted dense coverage. SQLite independently supplied the triangular coverage sample. An 8,000 by 5,000 simple triangle stepped every row while retaining less than 4 KiB of edge and crossing scratch. This tests coverage generation and selected pixel lookups, not a fully painted 40-million-pixel page. Pinned native and WASI metadata passed in `20261228T154637627Z-99522-abegnj`.

This model needs real paid reservations, recoverable allocation refusal at subrow boundaries, bounded ordering work for large active-edge sets, and a shared row window for multiple clipping cursors before product use. An ordinary allocation failure in its middle can still abort the whole model. Rectangles now use the separate mounted analytic path described in [PDF-ANALYTIC-RECTANGLE-1514.md](PDF-ANALYTIC-RECTANGLE-1514.md).
