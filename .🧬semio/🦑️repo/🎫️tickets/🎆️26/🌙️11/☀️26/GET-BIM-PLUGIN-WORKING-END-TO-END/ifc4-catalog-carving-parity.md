# IFC4 catalog carving without declaration changes

The probe independently validated the checked-in IFC4 EXPRESS source against its manifest SHA-256, extracted the complete catalog and rendered the existing and two proposed source budgets in memory. An SQLite table with a composite primary key checked uniqueness, each complete declaration statement hash, and exact parity with the baseline across partitions. Assembler metadata matched after excluding only generated component calls.

| Source limit | Largest emitted unit | Entity crates | Total crates | Exact declaration rows |
| --- | --- | --- | --- | --- |
| 256 KiB | 261,968 B | 9 | 12 | 1,222 |
| 192 KiB | 196,300 B | 12 | 15 | 1,222 |
| 160 KiB | 163,565 B | 14 | 17 | 1,222 |

Both smaller partitions preserved every baseline statement and its schema metadata. Managed runs `20261209T223500039Z-47143-v6m24x` and `20261209T223539228Z-47954-o8wbta` agree for the shipped TypeScript catalog and a fresh extraction. The experiment did not compile Rust, so the new partitions' actual RSS and elapsed-time costs remain unmeasured.

The baseline check found an independent drift that predates the carve. Ten of twelve shipped Rust component files match a fresh 256 KiB render. The two differing components and the existing neutral fixture reflect older comment or whitespace bytes in `IFCMIRROREDPROFILEDEF`, `IFCCONSTRAINTSPARAMBSPLINE`, `IFCGETBASISSURFACE` and `IFCMAKEARRAYOFARRAY`. The shipped TypeScript catalog and pinned-source extraction agree on their new statements. The old hashes match the shipped Rust assertions exactly. Evidence `20261209T223514660Z-47437-rvgzes`. A bounded regeneration needs the new component manifests, assembler, workspace membership and validated fixture updates together. The active source cut and queued native checkout were left untouched while they can still produce acceptance results. [Measured memory budget](ifc4-catalog-shard-budget.md)
