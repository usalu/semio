# Provenance progress rate

The receipt owner throttles human-facing progress to the first row and then at most one row per 1000 ms, without a sleep. Work is cumulative filesystem operations, not a count of build records. Physical budget and cancellation checks remain per observation. Consequently one printed line per second does not establish a per-record wait; compare cumulative work and bytes for actual throughput. No actionable defect was proven and no build or cache was touched.
