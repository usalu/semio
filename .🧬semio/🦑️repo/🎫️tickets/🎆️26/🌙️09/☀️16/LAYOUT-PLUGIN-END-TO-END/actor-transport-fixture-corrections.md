# Actor Transport Fixture Corrections

The two metadata inventories now include the existing `PendingEntry.activationGeneration` field and its 16-byte logical field charge. The inbox inventory also includes the existing generation on job messages and `terminalActor` on failed responses. These inventories describe source records; their byte totals are logical models, not measured heap.

The activation fixture now expects one retry from the exact old owner while its original closure remains pending. The test verifies that the retry reaches the original worker with the original generation, never the other worker, and that the replacement remains active. The separate pending-custody law establishes that a lookalike cannot retry and that retry stops after paid closure.

The managed OS actor transport suite ran with the existing OS Vitest configuration, `SEMIO_TEST_LEVEL=long`, one worker, and a 768 MB capacity reservation. Run `20261209T233541170Z-77962-sumtnp` passed all 189 tests in one file. Two earlier runs revealed the additional stale job-message and failed-response inventory fields; both were corrected before the passing run. No production code or cold typecheck was run.
