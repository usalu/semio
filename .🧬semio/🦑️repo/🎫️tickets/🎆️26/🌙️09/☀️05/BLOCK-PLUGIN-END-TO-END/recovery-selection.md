# Recovery selection identity

DocumentLibrary now forwards the saved version identity (kind, revision, savedAt and bytes) to the browser library when recovering previous or proven versions. Both the stalled document and startup cover use the previous selection; the last-opened action uses the proven selection. Existing recovery-selection component tests exercise each action and verify the resulting copy and source bytes. Browser store library tests cover rejecting changed selections.

Targeted component test and typecheck were requested through repo MCP.

Verification could not complete: focused test and typecheck remained queued for machine capacity and were cancelled. Blocker g1-m16-1230 records the scheduler delay.
