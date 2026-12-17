# CAS Recovery Transition

Removed the obsolete image-volume compaction registration, schema, implementation and tests. CAS content collection remains registered. Recovery now measures and relieves the partition containing the plain CAS directory directly.

The focused disk recovery suite was attempted twice. The first run exposed the removed `casMeasuredPathV1` export, which was resolved by the partition transition. The second stopped before tests because native image availability reads the missing `ImageProtocol.const.reclaim.availability` schema property. The live repo build also reports a missing `repositoryPartitionReclaimRuleV1` export. These failures are outside the CAS recovery transition.
