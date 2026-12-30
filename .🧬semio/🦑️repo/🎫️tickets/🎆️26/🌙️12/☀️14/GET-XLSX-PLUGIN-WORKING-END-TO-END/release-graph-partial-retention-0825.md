# Release graph partial memo retention

The December 28 release graph's worker handed over after 168 owner checks, 2,203,209 verified memo rows, 29 restored checkpoints and 16 durable new checkpoints. It spent 264,222 ms on periodic partial publication and 61,121 ms on final partial publication. Both reported zero durable memo owners. The succeeding worker restored the individual checkpoints and repeated the memo checks.

The actual cache inventory `20261228T082143703Z-3005-4a5ril` contained 328 partial files in the release scope, totaling 1,604,379,257 bytes against a 1,610,350,592-byte budget. The writer's own holder sheltered every older file in the scope. A neutral small-volume fixture reproduced the refusal in `20261228T082330328Z-7983-3oat03` and independently calculated the expected survivors using SQLite. The earlier retention scenarios still use the Python oracle.

The writer can now retire its own oldest segments during publication, preserves the new segment and honors all other live holders. It checks that enough eligible bytes exist before attempting capacity eviction and drops cached witness entries for files it retires. Unrelated reader-driven cleanup continues to honor all live holders. An active peer hold causes the publisher to remove the attempted addition and keep the prior files. The full 11-case partial segment suite passed in `20261228T082457320Z-11672-tmjevb`. This includes the previously missing restart fixture and schema, authored against the existing test contract after two fleet reads yielded no copies.

Blocker `g1-m11-984` tracks rollout. This source fix has not been loaded into the already-running release graph service. No live memo files were manually removed or rewritten.

The final retention run `20261228T082550559Z-13905-hclrut` passed all 11 cases with the additional oversized-candidate check. The writer kept the existing files when an attempted segment could never fit under the volume budget.

The managed release entered its final scheduled handover at 08:36 UTC after 328 owner checks, 3,472,091 verified memo rows, 45 restored checkpoints and 13 new durable checkpoints. The final replacement started with a 1,776 MB reservation and began verifying the previous memo.

## December 28 12:37 UTC recovery read

The graph load code seeds the selected owner memo and sibling partial segments before it asks the dedicated owner checkpoint or persistent half cache to recover a missing owner. The current XLSX pass records recovery through memo hits and increasing verified rows after the scheduler selected its solo-worker mode. Its dedicated checkpoint counter is zero.
