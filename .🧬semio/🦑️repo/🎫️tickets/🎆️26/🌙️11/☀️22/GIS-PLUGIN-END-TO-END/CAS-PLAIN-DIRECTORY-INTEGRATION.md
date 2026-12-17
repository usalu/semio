# CAS Plain Directory Integration

The CAS store now rejects a root that is a file or symbolic link using the plain-directory volume observation and bilingual refusal. The obsolete mount gate and its image-specific tests were removed; no production code referenced the gate and its schema definition had already been removed.

The focused volume test passed all five cases, including the store refusal and the independent Python oracle, against source snapshot `c269fa2cf329`. Five files used by that test changed during execution, including the independently edited compaction module. The live repo launcher also reported the missing export `repositoryPartitionReclaimRuleV1` from the storage enforcement budget module.

The later remote-cache schema inspection found the authored `CacheArchiveHeader` definition present and referenced by the archive validator. The receipt observer ran twice with `SEMIO_OFFLOAD=never` and exited zero without output; this confirms launch only, not the presence of a receipt.
