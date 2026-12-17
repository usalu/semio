# Storage Budget Refactor Audit

Live promotion refuses the maintenance module because its budget-root imports are absent. This is a broader incomplete contract change: the current budget root exports none of `repositoryPartitionReclaimRuleV1`, `repositoryPartitionGrowthRecordV1`, `repositoryPartitionGrowthTargetV1`, `repositoryPartitionReclaimDueV1`, `repositoryRustReclaimWaitDueV1`, or `repositoryPartitionRegrowDueV1`; the maintenance caller still invokes each. Its current partition interface also omits `imageShards`, while image placement and maintenance consume it.

The live budget schema is a closed fixed-partition declaration with no elastic, reclaim or shard fields, while the live budget policy still declares those fields. Consequently restoring only the reported imports would not yield a coherent budget: the root validator rejects the policy and callers still lack their typed fields and behavior. No complete replacement implementation was found in the storage tree. The existing generic elastic and native image functions do not establish the missing partition-specific decisions and custody transitions by themselves.

No storage or production source was changed. A safe completion requires the owner of the concurrent storage redesign to settle the intended policy/schema, maintenance and image placement contract together; adding guessed adapters would conceal the mismatch.

## Current Schema Comparison

The closed-object comparison of the current policy against the current schema finds these `instancePath` and keyword differences:

- Root (`""`), `required`: `hostFloor`, `budget`, `laneBudget` are missing.
- Root (`""`), `additionalProperties`: `elastic`, `reclaim` are present.
- `/partitions/rust`, `additionalProperties`: `imageShards`.
- `/partitions/tools`, `additionalProperties`: `hostSharePercent`, `needBytes`.
- `/partitions/dependencies`, `additionalProperties`: `hostSharePercent`, `needBytes`, `imageShards`.
- `/partitions/state`, `additionalProperties`: `hostSharePercent`, `needBytes`.
- `/partitions/diagnostics`, `additionalProperties`: `hostSharePercent`.
- `/partitions/nx`, `additionalProperties`: `hostSharePercent`, `needBytes`.
- `/partitions/leases`, `additionalProperties`: `hostSharePercent`.

This is a direct closed-object comparison, not a complete schema validation. The six maintenance imports and shard-bearing production consumers remain unresolved in the current budget owner. Deleting the rich policy keys or inventing the missing fixed values would change the storage design while leaving those consumers inconsistent; there is no narrow safe policy-only repair.
