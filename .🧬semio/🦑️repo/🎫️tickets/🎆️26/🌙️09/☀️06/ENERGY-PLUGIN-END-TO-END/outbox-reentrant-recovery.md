# Outbox drain recovery handoff

The mounted durable writer notified its observer after clearing a storage failure, while the old drain was still registered as running. An observer could synchronously admit another append; `schedule` reused the finishing drain and the newly accepted work had no owner after it returned. The real-owner regression failed in run 20261231T201744696Z-39302-fya3y0: rows `a, b` persisted but accepted `c` was stranded after `settled()`.

On successful drain completion the owner now clears its running handle, then starts another drain if append or removal work arrived during the handoff. Failure still follows the existing backoff path. The current schema-backed language-neutral fixture covers the accepted sequence, with an independent SQLite transaction oracle in run 20261231T201833009Z-45034-yczabo. The actual owner suite passed 21 tests and 66 assertions in run 20261231T201833014Z-45035-lbkj63, including synchronous recovery-notice append, microtask removal, quota retry, close, persistence and existing ownership cases.

This addresses handoff of work already admitted to one current writer. It does not provide the separate frame identity protocol, cross-release writer exclusion, scope revert quiescence, real browser predecessor concurrency, or native compressed reopen.
