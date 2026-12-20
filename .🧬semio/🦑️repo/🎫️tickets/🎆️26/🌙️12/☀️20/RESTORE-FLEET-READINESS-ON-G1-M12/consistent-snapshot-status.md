# Consistent Snapshot Status

The test-file run 20261220T164433516Z-58044-f11j2q captured consistent snapshot sha256:1e4f48b181af. Both added green-install tests passed (busy retries and cancellation), but the overall test file failed; local output does not identify a failing assertion and fleet-routed execution was also in progress. Promotion reported missing storage maintenance exports retireRepositoryProductLaneIfQuiescentV1, recoverRepositoryRustPassStorageV1, and relayoutRepositoryPartitionIfQuiescentV1; blocker g1-m12-1043 records this. A later source search confirms no matching exports locally.

Replica synchronization and daemon were running, with 1,072 incoming files queued and 292 overwritten files retained in .cache/f/lost. Fleet readiness reported replica-catching-up. These figures are snapshots and must be rechecked. The earlier cargo check was cancelled under memory pressure and is not a pass. The collect dry run 11aea1380e95 did not reach a terminal result during its client observation period.

Recheck the missing exports on the converged tree, diagnose the complete test failure, rerun verification, and confirm setup ready and scheduler registration before closing this ticket.
