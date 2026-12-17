# XLSX worksheet-owned row boundaries

December 13, 2026 at 19:07 Europe/Berlin.

The staged private worksheet storage now owns its original-row driver and final worksheet merge over the same scheduler and copy. A row is admitted using the first dense ordinal selected by the scheduler. The row driver preserves its exact lookahead until it returns the row result. While it is live, the worksheet writer remains fenced. Cancellation drains the driver and leaves the writer fenced without acknowledging the row. The same storage also accepts an empty missing row without allocating worksheet XML and checks the original sheet and issuer before paying for that boundary.

Run `20261213T180625912Z-92925-0avzpb` passed 20 tests. lxml and openpyxl independently read the three frozen worksheet results, covering pruning, insertion, a styled row, foreign XML, and an implicit successor. Run `20261213T180641844Z-93180-cyjkq6` passed the source-bound empty-cell test using the same updated scheduler as the row owner. The staged code and exact preimages are in `🗑️generated/store-worksheet-storage-row`.

The multi-row fixture previously used the worksheet row number as the journal ordinal. That conflicts with the missing-row writer, which uses the first dense input ordinal. I updated both fixture branches to use the scheduler's ordinal, and the same output oracle passed. The fixture still models the private worksheet copy at ingress, some authored rows, and native allocation effects. It verifies staged row and worksheet boundaries, while the registered retained editor path still needs its outer forward preparation, bounded exterior comparison hookup, and mounted acceptance.

The Hub audit found that all-unchanged delivery depends on a typed warning recipient and a receipt-free completion outcome. The staged owner-return seam has a passing stand-in test. It is not a complete native success path. [Hub audit and candidate](🗑️generated/durable-unchanged-hub/RESULT.md)

The local host had about 370 MiB free against the 13.5 GiB hard build floor, and the fleet scheduler snapshot was unavailable during the sampled build preflight. The staged lightweight checks completed without writing live product files.
