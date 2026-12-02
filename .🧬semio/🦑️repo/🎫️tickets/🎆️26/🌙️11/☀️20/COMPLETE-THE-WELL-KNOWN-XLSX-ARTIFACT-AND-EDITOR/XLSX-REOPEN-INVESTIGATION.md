# XLSX Local Reopen Investigation

The German journey saved a valid workbook but observed zero editor windows within its 120-second reopen wait. The saved workbook is byte-identical to the workbook resaved by the earlier successful journey (SHA-256 `a1c313d7f1d1a3ff56b9ffbbe4f89288a4a4c5de0869341fb90ef1e9cb05198c`); corruption or a difference in the exported XLSX cannot explain the discrepancy.

The earlier successful run recorded load replay progress of 3,172 of 3,192 at 221 seconds of the overall journey and completion by 245 seconds; its reload replay similarly reached 3,117 of 3,138 at 342 seconds and completed by 360 seconds. Those timestamps are relative to the whole journey, not durations of the individual loads. Reopening includes a whole-document history replay and the framework exposes progress and refusal status for it.

The failed run did not capture a refusal or replay progress, so a runtime defect, a stalled replay, and a load-sensitive timeout cannot be distinguished from that result alone. The failed run occurred during heavy machine resource contention; this supports investigating timing but does not prove it caused the failure. A fresh isolated host and a bounded longer observation with progress and refusal capture are needed to distinguish these possibilities.
