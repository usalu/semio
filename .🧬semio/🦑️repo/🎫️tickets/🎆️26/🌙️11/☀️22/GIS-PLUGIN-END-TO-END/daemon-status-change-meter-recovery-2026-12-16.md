# Daemon Status Change Meter Recovery

Install run `20261216T015144595Z-71094-b36055` compiled the repaired sidecars but failed E0061 in the replica daemon: `write_status` now requires a changes snapshot. The existing report owner defines `ChangeMeter`, and the engine exposes `stats.folded_events` as its monotonically accumulated journal-fold count. The daemon now retains one meter for its turns, samples that live counter at each status tick and passes the resulting record to the status writer. No null or fabricated snapshot is passed.

The existing Rust meter test compares its rate against an independent Python model. The release build and Rust test have not yet been rerun after this wiring repair; no compiler success is claimed.
