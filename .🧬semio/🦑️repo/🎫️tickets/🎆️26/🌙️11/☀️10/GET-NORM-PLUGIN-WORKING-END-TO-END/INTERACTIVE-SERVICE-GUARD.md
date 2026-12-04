# Interactive Service Guard Admission

The preview held a retained capacity grant, but the guard could still suspend its descendants or a classified ancestor whose signal scope included the preview. An admitted reservation alone did not identify interactive service work.

The explicit capacity operation interactive-service requests an interactive, retained reservation with an explicit memory amount. Inherited or handed-over reservations cannot impersonate its dedicated grant. The capacity ledger charges the full service reservation for its lifetime rather than applying the ordinary settled or idle reductions. The warden recognizes only valid grant records with this operation, priority, retained reservation, and verified holder start time. It totals the process-tree charge against the original reservation and protects every guard signal scope intersecting an in-budget cohort. The ordinary keep-running allowance counts a protected service so eligible batch work can be shed. The protection only applies to guard suspension; danger, caps and ceiling decisions are unchanged. A missing, stale or over-budget cohort has no protection.

The focused fixtures use an independent SQLite recursive query for the cohort sum and cover ancestor scopes, stale identity, over-budget cohorts, critical danger and ceilings. A separate command integration test checks the live grant record and its release. Test runs are subject to the host capacity gate; consult the task results for their status.

## Scheduler Admission

Explicit interactive capacity services submit the schema-backed service job class before scheduler admission. One service is allowed per owner independently of the ordinary per-owner work limit. Both service and ordinary work remain subject to the same global concurrency, memory accounting, weighted fair ordering, event history and capacity admission. A second service of the same owner waits until the first ends. The prior compile-class preview must end after the new service has acquired its actual grant.

The scheduler store reads checkpoint and journal records with JSON.parse and replays events without checking the closed class schema (scheduler store lines 70–86); the submitted-event reducer copies the class directly. Existing pinned runners therefore do not reject service records. Their older tick still counts services among ordinary owner work and cannot enforce the new one-service bound, so submit only one new service per owner until those runners exit. Global concurrency and memory accounting still apply.

The scheduler regression ran through repo test-file under the normal capacity gate. It checks explicit command classification, same-owner service and compiler limits, global and memory bounds, completion history, and uses SQLite and Ajv as independent checks.

An independent managed read-only Bun query passed the live classification, same-owner service and compiler admissions, second-service exclusion, global concurrency and low-memory checks. The official fixture passed both tests with 28 assertions through repo test-file after waiting for its 768 MB grant (snapshot 756ca6f61063).
