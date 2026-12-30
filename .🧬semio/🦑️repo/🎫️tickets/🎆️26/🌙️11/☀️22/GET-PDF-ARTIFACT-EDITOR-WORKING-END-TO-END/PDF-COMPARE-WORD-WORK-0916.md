# Resumable word alignment

The editor already bounds two-sided word comparison to four million cells, but it computes the entire score matrix and traceback in one Compare step. The ticket prototype fills the matrix backward with two score rows on the shorter string and one traceback direction per real cell. It limits each fill turn to the supplied cell budget. A separate caller can then traverse any number of directions before yielding. Ties still remove a word before adding one, including when the storage axes are transposed. Empty sides require no matrix cells.

At 2,000 × 2,000 words the existing score matrix occupies 16,016,004 bytes. The two prototype rows and direction tape occupy 4,016,008 bytes before collection headers. The prototype reserves the direction tape once after confirming the limit, then writes only the next slice. The budget counts cells. Repeated comparisons of long tokens need their own work accounting before the product schedules this as a wall-time bound.

The Rust prototype matched all 3,977 vectors against an independent full-matrix implementation for exact traversal and jsdiff for minimum edit count. The check includes transpose ties, empty ranges and a 4,000,000-cell pair and verifies the budget on each turn. The red run with the implementation absent is 20261228T091613641Z-51935-wy1l3n. Green is 20261228T091646740Z-55179-yictth.

This is detached. To mount it, a retained page-pair phase must own its word ranges, amortize shared prefix and suffix scanning, charge new tape capacity and work, bound traceback and retain unchanged report spans and anchors. It must release the unfinished tape when the original Compare owner cancels or is replaced. No active build is assumed to include this prototype.
