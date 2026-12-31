# Exact local document-message admission

The mounted authenticated browser actor now receives the exact result of its local document-backbone message. It checks actor ownership before submitting and uses the same worker's decoding, scope, capacity, archive and outbox owners as legacy message dispatch. The result reports local admission. Hub acceptance and durability still use their existing receipts.

The earlier actor path inferred admission from aggregate byte and message deltas measured across an await. Another group may be acknowledged during that interval. The test pauses the current group's last part in verification, then acknowledges the prior two-part group and lets the current verification finish. The total pending message count changes by minus one across that accepted submission. The new response still reports success. Malformed input and input addressed to another document report refusal. SQLite independently checks the final retained part count and byte sum.

- The new regression reached the mounted owner and failed on the missing exact result in `20261230T184817171Z-40873-owkmeo`.
- The worker, receipt, scope and exact close-dispatch group passed 19 tests and 128 assertions in `20261230T184844473Z-42255-76r9st`. The adjacent mounted actor dispatch and effects group passed 32 tests and 419 assertions in `20261230T184915949Z-43835-n7hmng`.
- The live publisher source matched app channel 29 in `20261230T184844047Z-42256-otitgr`.

The exact-response correction lands independently of the wider mutation ingress queue. Interleaved groups may still be refused. A shared queue must also preserve ordering relative to ordinary mutations, register archive coverage at intake, hold each promise through close, and invalidate retired actors precisely. [Queue integration review](atomic-queue-order-review.md) The focused test exercises the mounted worker against controlled writer and socket ports. Candidate-browser storage and cross-tab recovery remain pending.
