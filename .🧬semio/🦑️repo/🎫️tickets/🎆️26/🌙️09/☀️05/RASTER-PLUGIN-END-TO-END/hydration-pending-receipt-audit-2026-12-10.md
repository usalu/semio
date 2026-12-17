# Hydration Pending Receipt Audit

The archive parent hydration Pending branch used to report at least one copied item even when its original retained receipt was empty. The maintenance ladder treated that fabricated receipt as progress and cleared the archive stall witness. The branch now reports the original receipt unchanged. A ready envelope still reports its separately paid owner handoff; errors and retirement continue to carry their original receipts.

The maintenance ladder stops its current loop on an empty receipt. The reactor independently includes live, funded document archive maintenance in its more-work decision in `poll-kernel-turn/🦀️.rs`, so a subsequent turn can resume a real zero-receipt phase transition. The existing stall ceiling is unchanged.

`hydration-pending-receipt.json` records empty, paid copying, and paid retirement cases. The ticket's SQLite/Python oracle checks those cases and the pending branch source contract; it failed on the old branch and passed after the repair. This lightweight source-level check is not an executed native hydration integration test. The browser and native integration remain under the parent task's coordinated verification.
