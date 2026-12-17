# Bun Layout Investigation

The recorded run started at 19:58 and reported 1,172 live source changes during execution. Its dependency sync stale report identifies the root scope. The current root `bunfig.toml` has the exact five required install settings; a search including ignored files found no other authored Bun configuration. The live materialized schema and parsed root configuration agree under both the repository validator and Ajv, and the canonical projection matches the install table. No present mismatch was found to repair.

Direct invocation of the complete producer function is currently blocked by the unrelated missing `repositoryPartitionReclaimRuleV1` export in the cache budget module. A fresh managed run is needed to establish whether the historical refusal persists against the current source.
