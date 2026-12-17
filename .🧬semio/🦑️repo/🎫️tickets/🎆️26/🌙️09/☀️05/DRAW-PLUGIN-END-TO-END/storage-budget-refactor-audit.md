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

## Directory Budget Rollout

The new schema defines `hostFloor` as a minimum and volume percentage, `budget` as the `native-directory` meter and ENOSPC relief attempts, and `laneBudget` as maximum total bytes, bytes per capture and maximum lane count. The new floor owner implements the corresponding host-floor, write admission, retry and lane-admission functions, but the live policy still supplies none of those three objects. Cargo pool and GC already call the new host-floor functions; the ENOSPC wrapper has an independent default from the disk-recovery schema.

Other authored policies offer related but not identical evidence: machine storage declares a 24 GiB/10% host floor with alignment, disk recovery declares one write-relief attempt, and snapshot storage declares six lanes. These policies alone do not prove that their scopes and floor rounding should be unified. The subsequent audit below found the intended directory-policy values in the rollout owner's running log.

The current budget root also exposes `requireRepositoryPartitionFitsHostV1`, which calls the old `partitionNeedBytesV1(policy as never)`. That function derives image floors from `elastic` or per-platform `needBytes`, both forbidden by the new schema. Removing those old fields to satisfy the new schema would silently make this gate return zero for every partition. The former image maintenance and shard callers still expect the old budget fields and six functions absent from the root. Completing the rollout therefore requires coordinated decisions and edits across budget policy, schema, partition admission, directory/image owners and maintenance; it is not a local declaration fill-in. This audit made no production or storage changes.

## Authored Rollout Evidence

The separate `BUILD-SEMIO-TECH-PLAY-ON-WORKER/storage-directory-backend.md` running log, step 7, explicitly records the intended directory policy: `hostFloor` is 16 GiB and 10%; `budget` uses `native-directory` and one relief attempt; `laneBudget` is 32 GiB total, 2 GiB per capture and 16 lanes. The language-neutral lane-admission fixture exercises the same 32/2/16 values, but the running log supplies the evidence that these are intended production values. The same log explicitly says the old elastic keys must remain until the image-grow stack, its consumers and tests are removed together; it identifies that work as unfinished. Its companion design calls for a coordinated fleet switchover to plain directories. The local live policy still has the old keys and lacks all three new objects, and image-dependent consumers and mounts remain in use. These documents resolve the values but do not make a local policy-only migration coherent or authorize changing live storage.

## Current Mixed Migration State

The three new policy objects have since appeared. Fourteen old declarations remain forbidden by the current closed schema. Their consumers are not all gone: native doctor grow reads the partition `hostSharePercent` and per-platform `needBytes` and the top-level `elastic` rules; native Cargo lane-growth reads `rust.imageShards`; TypeScript Cargo lane placement also reads it; and a new budget reclaim owner still reads `elastic` and `reclaim`. The fixed maintenance module has meanwhile been reduced to a reclaim function that explicitly refuses because its scoped adapter is unavailable. Thus deleting the old fields alone would change or break still-present owners.

The separate migration ticket's image-stack removal logs describe those owners and the boot image opener as deleted, yet the current replica still contains them. In particular, the replica boot shell still calls `attach_images`, native Cargo still requires `fixed.dmg`, and the doctor retains image growth. Those logs also state that no full build or test followed the deletions and warn that replicas can restore older files. The ticket's only relevantly named patch is an older image-budget change, not the complete removal. No bounded authoritative apply-ready source set or passive complete store fold was found. A coherent source cut and coordinated review of the still-mounted stores are required before reconciling the coupled migration on this retired replica; this audit did not edit source or storage.
