# Diagnostic leftovers removed

Paths relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/` (line numbers = removed lines before the edit).

- `🪜️maintenance-ladder/📥️staging/🏪️lifecycle-stores/🦀️.rs:68`: CLOSEDIAG block (CALLS/ITEMS/ZERO statics, eprintln).
- `🧵️instance/📥️staging/🔒️close-ladder/🦀️.rs:134`: CLOSEDIAG RUNGS block; `let rung_now=...` restored to `match self.close_rung_now(){`. Kept the `drop(self.ingest.poll_snapshot_read.take())` in `CloseRung::Begin` (not a probe).
- `⚛️reactor/🏃️runtime/📥️staging/♻️reactor-lifecycle/🧯️cleanup-pumps/🦀️.rs:347`: `fn mark(i)` probe plus all eight `mark(n);` calls in `advance_source`. Kept `runtime_close_job_starved` and `last_reading`.
- `⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/🦀️.rs`: `DIAG_BRANCH` static (~line 297) and its four `fetch_add` calls in `runtime_close_cleanup_pump_one` (~312, 331, 355-358); the `TURNS`/timing/`ran`/eprintln CLOSEDIAG probe in `plugin_step_close_cleanup` (~455). Kept the bounded `RUNTIME_CLOSE_PUMPS_PER_TURN` pump loop with its `why` exit logic (product logic, not a probe), `runtime_cleanup_reading_label` and `last_reading`.

Whole-tree grep of `🧰️framework` and `✏️s` (.rs/.ts/.tsx) for `CLOSEDIAG|TEMPDIAG|VPHASE|TRACE-WORST|DIAG\]|DIAG_BRANCH`: 0 matches remain.
