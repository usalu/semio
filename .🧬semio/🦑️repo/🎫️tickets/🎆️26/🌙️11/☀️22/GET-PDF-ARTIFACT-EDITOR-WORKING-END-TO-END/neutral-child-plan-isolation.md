# Neutral Child Plan Isolation

The parent invocation supplies SEMIO_BUILD_PLAN_REPLY to its own execution. A declared neutral child has its own request and cannot use that parent selection. The projected environment removed the graph pin variables but inherited the plan reply, causing invocationPlanRequestV1 to skip planning and use the wrong graph slice. The projection now also clears PLAN_HANDOFF_V1 using its canonical constant. The plan handoff writer provides no other companion keys.

The pinned-reader test compares a plain inherited environment with the projected environment using Bun assertions and verifies an unrelated language setting survives. Before the fix, repo test-file reproduced the failure (3 pass, 1 fail; child retained the parent reply). After the fix, the repository-managed Bun test passed all 4 tests and 9 assertions. repo limits passed for both changed files. The full PDF route was not rerun by this subtask.

The existing external watch receiver was evaluated as an additional independent check. Its repository test-file run on g1-m06 did not reach a successful receiver: the snapshot lacked the mit-bestand document catalog, and the authority run produced no law-authority.json. Direct Bun execution lacks the issued process envelope required by that test. The experimental receiver changes were removed, leaving the verified focused regression above.
