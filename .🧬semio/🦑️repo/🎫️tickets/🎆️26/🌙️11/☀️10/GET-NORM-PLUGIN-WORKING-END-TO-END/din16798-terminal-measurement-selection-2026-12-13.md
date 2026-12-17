# DIN EN 16798-17 terminal measurement selection

[SmartLivingEPC D2.1, Table 17, PDF p. 96](https://www.smartlivingepc.eu/en/Project%20Results%20%20Documents/Deliverables/D2.1.pdf#page=96) identifies guidance for selecting inlets/exhausts to measure when airflow measurements are performed, citing §6.4.2.6. The table marks Method 1 applicable, Method 2 not applicable. VE-38 covers terminal observations; VE-34 records a general measurement count and cannot establish whether airflow was measured or how terminals were selected.

The narrow owner explicitly records whether terminal airflow measurements were made, their selected terminal scope, selection guidance and a reference. None, unknown and inaccessible/undetermined are distinguished; no generic site measurement count is interpreted as airflow evidence. Record the inspector's guidance without inventing a sampling formula or asserting representativeness.

## Verification

VE-46 retains the four optional fields across schema, mutation, native/TypeScript SQLite and bilingual Properties. Neutral cases cover the conditional Method 1 result, absent measurements, missing guidance, unknown method and Method 2 omission. The independent SQLite and schema suite passed 52 tests and 316 assertions (`20261213T073819221Z-27546-ixufk1`). All-family trace passes with 46 DIN16798 rows (`20261213T073900797Z-28866-fd2vt7`), the staged bilingual hosted scenario transpiles (`20261213T073900800Z-28865-p2kzdk`), and the static overview test passes 29 assertions (`20261213T073900801Z-28868-znzfuz`). Native report tests and mounted browser verification are staged but not run.

During implementation, field metadata was independently replaced by an older replica cohort. It was guardedly restored from immutable snapshot `e6135d147512244a42e7cdb643b9f4c444bd63a1c12e8acb9a17cb4c8df4e601`, retaining the before-image in `din16798-meta-replica-drift-preimage.json` (`20261213T073708252Z-26089-zt0tnz`). A 07:39 source readback confirmed VE45 and VE46 identifiers in the current owner, both SQLite paths, retained admission, tests and metadata (`20261213T073918799Z-29287-jils06`). Local checks do not prove future replica convergence.
