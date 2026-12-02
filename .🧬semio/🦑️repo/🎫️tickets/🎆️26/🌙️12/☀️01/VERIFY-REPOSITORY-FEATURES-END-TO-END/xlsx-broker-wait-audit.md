# XLSX Broker Wait Audit

The durable receipt log reported semio_framework_value_native_schema_engine waiting at queue place 2 for 96 seconds, needing 631 MB against a 919 MB budget with a zero grant. The following progress lines show compilation increasing from 135 to 138 at 13.2 minutes and 139 at 13.7 minutes, with admitted-wait falling to zero. This demonstrates eventual progress, not a persistent deadlock; the log alone does not identify the precise reservation responsible for that particular wait.

The mounted-base log separately records a cargo-orchestration wait with reserved-but-not-resident memory and other running work, followed by admission. Hub diagnostics record its run reservation growing to 5530 MB and eight jobs. A budget is not evidence that the full budget was unreserved and available to a queued unit.

No intervention is justified by these historical logs. Let active work finish and inspect current capacity and reservations if the queue stops progressing again; do not override capacity or stop unrelated jobs.
