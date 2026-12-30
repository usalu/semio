# Layout export page selection performance

Page sets now build contiguous ranges by filling words and masking their endpoints. Selecting an ordinal skips whole words by population count and scans at most the set bits in its target word. The upper endpoint clips at 512, and an index at the integer maximum produces an empty set instead of overflowing. This applies to PDF, PNG and SVG page traversal and preserves ascending document order.

Ten neutral cases cover sparse selections, boundaries at 64-bit words, clamping, backwards ranges and the integer maximum. SQLite independently emitted their selected indices. The isolated native runner compiled the actual PageSet definition. It reproduced an integer overflow before the change `20261227T152849882Z-70744-vbanfx` and passed all ten cases after `20261227T152908922Z-73465-f5fsgz`. The assertions are also mounted in the export options suite. The full native suite remains pending.
