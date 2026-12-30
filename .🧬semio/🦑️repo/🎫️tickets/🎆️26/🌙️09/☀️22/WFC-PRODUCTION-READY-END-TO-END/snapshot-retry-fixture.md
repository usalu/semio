# Snapshot retry fixture

Restored the missing owner-failure retry vectors: one held target may retry once; missing snapshots, zero or multiple targets, batches, exhausted retries and zero budget do not. The owner-failure suite passed three tests and sixteen assertions; an independent SQLite query agreed with all seven cases. No planner ran.
