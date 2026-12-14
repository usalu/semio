# Replica Segment Recovery

The observed g1-m17 segment 41 has a malformed complete line at offset 514533 inside the active writer head. The replica engine has a time- and turn-gated quarantine path that preserves the unreadable line locally but advances the cursor beyond it. That is a skip, so it does not establish strict causal recovery of the missing event. Newer-version events are not skipped.

The public replica interface exposes own-origin compaction and whole-store compaction, but no authoritative segment repair command. Neither is evidence that an active head can be repaired while preserving its events. The g1-m17 writer owner or coordinator must reconcile the original event and head under writer custody; no reader-side recovery path was established. No segment bytes were displayed or modified by this audit.
