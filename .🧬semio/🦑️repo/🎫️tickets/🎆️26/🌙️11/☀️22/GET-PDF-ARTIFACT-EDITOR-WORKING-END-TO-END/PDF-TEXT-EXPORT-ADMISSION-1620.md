# Plain-text export output admission

Text export now computes the bytes of a page from its text fragments before reserving output. It writes approved fragments directly into the document buffer. An oversized page cannot first allocate transient page-sized output strings, and a refused page leaves its earlier prefix and next-page cursor intact. The direct export utility uses the same spacing and line-break rules. The text collector still materializes its ordinary page-object representation.

The exact pre-change Rust extraction passed all output cases but performed four allocations at least 256 KiB for an accepted 512 KiB word, and three even when the configured output limit refused that word. Run 20261228T161918284Z-98548-n3a5yl.

The live Rust extraction passed the same language-neutral spacing, blank page, UTF-8, repetition and exact limit cases with independent SQLite byte counts. It used one large allocation for the accepted word and zero for the refused word. Run 20261228T161959346Z-3384-cww39i. This executed natively and produced pinned WASI metadata; the text input used a pre-decoded page-object fixture. A native repository regression covers a later refusal and exact-size retry through the real page structures. It awaits a linked test run, along with the browser and Pages candidate.
